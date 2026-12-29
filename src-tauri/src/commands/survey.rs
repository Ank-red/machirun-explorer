//! 報告書作成・一覧取得・調査中モード切替・写真参照の Tauri コマンド窓口。

use crate::commands::osc::{start_osc_internal, stop_osc_internal};
use crate::error::ExplorerError;
use crate::models::{
    CachedPhotoPose, CreateReportInput, CreateReportResult, DefaultPaths, OscConfig,
    PhotoDetectedEvent, Pose, ReportRecordSummary, SurveyModeResult, SurveyStatus, VrchatPhotoItem,
};
use crate::services::pdf_report::{PdfReportInput, generate_official_report_pdf};
use crate::services::report_store::{
    LocalReportArchiveParams, create_local_report_archive, is_symlink_or_reparse_point,
    list_report_records, to_opener_path, validate_open_directory_in_roots,
    validate_open_pdf_in_roots,
};
use crate::services::vr_overlay::sync_overlay_panel;
use crate::services::watcher::{
    ensure_allowed_photo_path, list_vrchat_photos as scan_vrchat_photos, read_photo_bytes_readonly,
    read_photo_preview_data_url,
};
use crate::state::{AppState, PhotoPoseCache, lock_or_err};
use chrono::Utc;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;

/// 写真シャッター検知時にフロントエンドへ送出するイベント名（座標は含めない）
pub const EVENT_PHOTO_DETECTED: &str = "explorer://photo-detected";

/// 監視処理エラー時にフロントエンドへ送出するイベント名
pub const EVENT_WATCHER_ERROR: &str = "explorer://watcher-error";

/// OS 標準の既定フォルダパス（報告書保存先・`VRChat` スクリーンショット監視先）を返す
#[tauri::command]
pub fn get_default_paths(app: AppHandle) -> DefaultPaths {
    DefaultPaths {
        reports_base_dir: resolve_explorer_data_root(&app),
        watch_dir: resolve_default_vrchat_watch_dir(&app),
    }
}

/// 許可されたベースディレクトリ配下にある非シンボリックリンク実ディレクトリを OS の既定アプリで開く
#[tauri::command]
pub fn open_directory(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<(), ExplorerError> {
    let allowed_roots = collect_allowed_open_dirs(&app, &state)?;
    let target = validate_open_directory_in_roots(&path, &allowed_roots)?;
    let open_path = to_opener_path(&target);
    app.opener()
        .open_path(open_path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| ExplorerError::Process(format!("対象を開けませんでした: {e}")))
}

/// 許可された報告書保存先ディレクトリ配下にある非シンボリックリンク実 PDF ファイルを OS の既定アプリで開く
#[tauri::command]
pub fn open_report_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<(), ExplorerError> {
    let allowed_roots = collect_allowed_report_roots(&app, &state)?;
    let target = validate_open_pdf_in_roots(&path, &allowed_roots)?;
    let open_path = to_opener_path(&target);
    app.opener()
        .open_path(open_path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| ExplorerError::Process(format!("PDF を開けませんでした: {e}")))
}

/// ディレクトリオープン時に許可するベースディレクトリ一覧を収集する
fn collect_allowed_open_dirs(
    app: &AppHandle,
    state: &AppState,
) -> Result<Vec<PathBuf>, ExplorerError> {
    let mut roots = collect_allowed_report_roots(app, state)?;
    if let Ok(dir) = app.path().app_config_dir() {
        roots.push(dir);
    }
    roots.push(resolve_default_vrchat_watch_dir(app));
    if let Some(active_watch) = lock_or_err(&state.watch_dir)?.clone() {
        roots.push(active_watch);
    }
    Ok(roots)
}

/// 報告書 PDF オープン時に許可するベースディレクトリ一覧を収集する
fn collect_allowed_report_roots(
    app: &AppHandle,
    state: &AppState,
) -> Result<Vec<PathBuf>, ExplorerError> {
    let mut roots = vec![resolve_explorer_data_root(app)];
    if let Ok(dir) = app.path().app_data_dir() {
        roots.push(dir);
    }
    if let Ok(dir) = app.path().app_local_data_dir() {
        roots.push(dir);
    }
    if let Some(configured_reports) = lock_or_err(&state.reports_base_dir)?.clone() {
        roots.push(configured_reports);
    }
    Ok(roots)
}

/// OS に応じた `VRChat` スクリーンショット既定フォルダを解決する
pub(crate) fn resolve_default_vrchat_watch_dir(app: &AppHandle) -> PathBuf {
    #[cfg(target_os = "linux")]
    if let Some(proton_dir) = find_linux_proton_vrchat_pictures() {
        return proton_dir;
    }

    if let Ok(dir) = app.path().picture_dir() {
        return dir.join("VRChat");
    }
    if let Ok(home) = app.path().home_dir() {
        return home.join("Pictures").join("VRChat");
    }
    PathBuf::from("Pictures").join("VRChat")
}

/// OS に応じた Explorer データ保存ルートディレクトリを解決する
pub(crate) fn resolve_explorer_data_root(app: &AppHandle) -> PathBuf {
    app.path()
        .document_dir()
        .ok()
        .or_else(|| app.path().home_dir().ok().map(|h| h.join("Documents")))
        .or_else(|| app.path().app_local_data_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
        .join("MachirunExplorer")
}

#[cfg(target_os = "linux")]
fn find_linux_proton_vrchat_pictures() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let steam_roots = [
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    for root in steam_roots {
        let pictures =
            root.join("steamapps/compatdata/438100/pfx/drive_c/users/steamuser/Pictures");
        let vrchat = pictures.join("VRChat");
        if vrchat.is_dir() || pictures.is_dir() {
            return Some(vrchat);
        }
    }
    None
}

/// 現在の調査中モード・写真監視・キャッシュ件数・OSC 状態を一括取得する
#[tauri::command]
pub fn get_survey_status(state: State<'_, AppState>) -> Result<SurveyStatus, ExplorerError> {
    build_survey_status(&state)
}

/// 調査中モード ON/OFF（`VRChat` 写真監視と OSC 受信の有効／無効スイッチ）を切り替える
#[tauri::command]
pub async fn set_survey_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
    watch_dir: Option<String>,
    osc_config: Option<OscConfig>,
) -> Result<SurveyModeResult, ExplorerError> {
    apply_survey_mode_internal(&app, &state, enabled, watch_dir, osc_config).await
}

/// デスクトップ・VR オーバーレイ双方から共有する調査中モード切替の実処理
pub(crate) async fn apply_survey_mode_internal(
    app: &AppHandle,
    state: &AppState,
    enabled: bool,
    watch_dir: Option<String>,
    osc_config: Option<OscConfig>,
) -> Result<SurveyModeResult, ExplorerError> {
    let mut warning: Option<String> = None;

    if enabled {
        let cfg = match osc_config {
            Some(c) => c,
            None => lock_or_err(&state.osc)?.config(),
        };
        if let Err(err) = start_osc_internal(app, state, cfg).await {
            warning = Some(format!("OSC 受信を開始できませんでした: {err}"));
        }

        if let Err(err) = apply_monitoring_internal(app, state, true, watch_dir) {
            let watch_msg = format!("写真フォルダ監視を開始できませんでした: {err}");
            warning = match warning {
                Some(prev) => Some(format!("{prev} / {watch_msg}")),
                None => Some(watch_msg),
            };
        }

        state.survey_mode.store(true, Ordering::SeqCst);
    } else {
        state.survey_mode.store(false, Ordering::SeqCst);
        let _ = apply_monitoring_internal(app, state, false, None);
        let _ = stop_osc_internal(Some(app), state).await;
    }

    sync_overlay_panel(state);
    let status = build_survey_status(state)?;
    Ok(SurveyModeResult { status, warning })
}

/// `VRChat` 写真フォルダを Read-Only 走査して一覧を返す
#[tauri::command]
pub async fn list_vrchat_photos(
    app: AppHandle,
    state: State<'_, AppState>,
    watch_dir: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<VrchatPhotoItem>, ExplorerError> {
    let target_dir = match watch_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        Some(dir) => PathBuf::from(dir),
        None => lock_or_err(&state.watch_dir)?
            .clone()
            .unwrap_or_else(|| resolve_default_vrchat_watch_dir(&app)),
    };
    let max_items = limit.unwrap_or(100).clamp(1, 500);
    let cache_arc = Arc::clone(&state.photo_pose_cache);

    let mut photos =
        tokio::task::spawn_blocking(move || scan_vrchat_photos(&target_dir, max_items))
            .await
            .map_err(|e| ExplorerError::Report(format!("写真一覧取得タスク失敗: {e}")))??;

    if let Ok(cache) = cache_arc.lock() {
        for item in &mut photos {
            item.pose_cached = cache.contains_pose(Path::new(&item.path));
        }
    }

    Ok(photos)
}

/// 許可ルート内の写真を Read-Only で読み込み、軽量 JPEG Data URL プレビューを返す
#[tauri::command]
pub async fn get_photo_preview(
    app: AppHandle,
    state: State<'_, AppState>,
    photo_path: String,
    watch_dir: Option<String>,
    reports_base_dir: Option<String>,
    max_edge: Option<u32>,
) -> Result<String, ExplorerError> {
    let mut allowed_roots = vec![
        resolve_default_vrchat_watch_dir(&app),
        resolve_explorer_data_root(&app),
    ];
    if let Some(active_watch) = lock_or_err(&state.watch_dir)?.clone() {
        allowed_roots.push(active_watch);
    }
    if let Some(explicit_watch) = watch_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        allowed_roots.push(PathBuf::from(explicit_watch));
    }
    if let Some(explicit_reports) = reports_base_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        allowed_roots.push(PathBuf::from(explicit_reports));
    }

    let target = PathBuf::from(photo_path.trim());
    let edge = max_edge.unwrap_or(960);

    tokio::task::spawn_blocking(move || read_photo_preview_data_url(&target, &allowed_roots, edge))
        .await
        .map_err(|e| ExplorerError::Report(format!("プレビュー読込タスク失敗: {e}")))?
}

async fn load_selected_photo_for_report(
    state: &AppState,
    allowed_roots: &[PathBuf],
    selected_path: Option<PathBuf>,
) -> Result<
    (
        Option<PathBuf>,
        Option<Vec<u8>>,
        Option<String>,
        Option<CachedPhotoPose>,
    ),
    ExplorerError,
> {
    let Some(raw_photo_path) = selected_path else {
        return Ok((None, None, None, None));
    };
    let canonical = ensure_allowed_photo_path(&raw_photo_path, allowed_roots)?;
    let bytes = tokio::task::spawn_blocking({
        let path_clone = canonical.clone();
        move || read_photo_bytes_readonly(&path_clone)
    })
    .await
    .map_err(|e| ExplorerError::Report(format!("写真読込タスク失敗: {e}")))??;

    let name = canonical
        .file_name()
        .and_then(|n| n.to_str())
        .map(ToString::to_string);
    let pose_entry = lock_or_err(&state.photo_pose_cache)?.get(&canonical);
    Ok((Some(canonical), Some(bytes), name, pose_entry))
}

/// セッション非依存で「報告書作成」（汎用公文書 PDF ＋ 座標非含有控え記録）を実行する
#[tauri::command]
pub async fn create_report(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateReportInput,
) -> Result<CreateReportResult, ExplorerError> {
    let title = input.core.title.trim().to_string();
    if title.is_empty() {
        return Err(ExplorerError::InvalidConfig(
            "報告書の件名を入力してください".to_string(),
        ));
    }

    let reports_base_dir = if input.reports_base_dir.trim().is_empty() {
        resolve_explorer_data_root(&app)
    } else {
        PathBuf::from(input.reports_base_dir.trim())
    };
    let document_number = input.core.document_number.trim().to_string();
    let report_date = if input.core.report_date.trim().is_empty() {
        chrono::Local::now().format("%Y-%m-%d").to_string()
    } else {
        input.core.report_date.trim().to_string()
    };
    let reporter = input.core.reporter.trim().to_string();
    let area = input.core.area.trim().to_string();
    let summary = input.core.summary.trim().to_string();
    let template = input.template.sanitized();

    let mut allowed_roots = vec![
        resolve_default_vrchat_watch_dir(&app),
        resolve_explorer_data_root(&app),
        reports_base_dir.clone(),
    ];
    if let Some(active_watch) = lock_or_err(&state.watch_dir)?.clone() {
        allowed_roots.push(active_watch);
    }

    let selected_path = input
        .selected_photo_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let (canonical_photo, photo_bytes, source_photo_name, cached_pose) =
        load_selected_photo_for_report(&state, &allowed_roots, selected_path).await?;

    let has_cached_pose = cached_pose.as_ref().and_then(|c| c.pose).is_some();

    let reports_base_dir_for_state = reports_base_dir.clone();
    let (record, page_count) = tokio::task::spawn_blocking({
        let copy_locally = input.copy_photo_locally;
        move || -> Result<_, ExplorerError> {
            let generated = generate_official_report_pdf(&PdfReportInput {
                template: template.clone(),
                document_number: document_number.clone(),
                report_date: report_date.clone(),
                title: title.clone(),
                reporter: reporter.clone(),
                area: area.clone(),
                summary: summary.clone(),
                source_photo_name,
                photo_bytes,
            })?;
            if generated.page_count == 0 {
                return Err(ExplorerError::Report(
                    "生成された PDF のページ数が 0 ページでした".to_string(),
                ));
            }

            let saved = create_local_report_archive(&LocalReportArchiveParams {
                reports_base_dir: &reports_base_dir,
                template: &template,
                document_number: &document_number,
                report_date: &report_date,
                title: &title,
                reporter: &reporter,
                area: &area,
                summary: &summary,
                pdf_bytes: &generated.bytes,
                source_photo_path: canonical_photo.as_deref(),
                copy_photo_locally: copy_locally,
                pose_cached: has_cached_pose,
            })?;
            Ok((saved, generated.page_count))
        }
    })
    .await
    .map_err(|e| ExplorerError::Report(format!("報告書生成タスク失敗: {e}")))??;

    *lock_or_err(&state.reports_base_dir)? = Some(reports_base_dir_for_state);

    Ok(CreateReportResult { record, page_count })
}

/// 指定ディレクトリ配下のローカル報告書控え一覧を新しい順で返す
#[tauri::command]
pub async fn list_local_reports(
    app: AppHandle,
    reports_base_dir: Option<String>,
) -> Result<Vec<ReportRecordSummary>, ExplorerError> {
    let base_dir = match reports_base_dir
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        Some(dir) => PathBuf::from(dir),
        None => resolve_explorer_data_root(&app),
    };

    tokio::task::spawn_blocking(move || list_report_records(&base_dir))
        .await
        .map_err(|e| ExplorerError::Report(format!("報告書一覧取得タスク失敗: {e}")))?
}

fn build_survey_status(state: &AppState) -> Result<SurveyStatus, ExplorerError> {
    let survey_mode = state.survey_mode.load(Ordering::SeqCst);
    let is_monitoring = lock_or_err(&state.watcher)?.is_monitoring();
    let watch_dir = lock_or_err(&state.watch_dir)?.clone();
    let cached_photo_count = lock_or_err(&state.photo_pose_cache)?.cached_pose_count();
    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = state.last_pose_received_at()?;
    let osc = lock_or_err(&state.osc)?.status(latest_pose, last_received_at);

    Ok(SurveyStatus {
        survey_mode,
        is_monitoring,
        watch_dir,
        cached_photo_count,
        osc,
    })
}

fn apply_monitoring_internal(
    app: &AppHandle,
    state: &AppState,
    enabled: bool,
    watch_dir: Option<String>,
) -> Result<bool, ExplorerError> {
    if !enabled {
        lock_or_err(&state.watcher)?.set_monitoring(false);
        return Ok(false);
    }

    let requested_dir = watch_dir
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .map(PathBuf::from);

    let mut current_dir = lock_or_err(&state.watch_dir)?;
    let target_dir = match requested_dir {
        Some(dir) => dir,
        None => current_dir
            .clone()
            .unwrap_or_else(|| resolve_default_vrchat_watch_dir(app)),
    };

    let target_meta = std::fs::symlink_metadata(&target_dir)
        .map_err(|_| ExplorerError::InvalidWatchDir(target_dir.clone()))?;
    if is_symlink_or_reparse_point(&target_meta) || !target_meta.is_dir() {
        return Err(ExplorerError::InvalidWatchDir(target_dir));
    }

    let needs_restart = current_dir.as_ref() != Some(&target_dir);
    let mut watcher = lock_or_err(&state.watcher)?;

    if needs_restart {
        let latest_pose_arc = Arc::clone(&state.latest_pose);
        let photo_cache_arc = Arc::clone(&state.photo_pose_cache);
        let app_handle = app.clone();

        watcher.start_watching(&target_dir, move |result| {
            handle_watcher_result(&app_handle, &latest_pose_arc, &photo_cache_arc, result);
        })?;
        *current_dir = Some(target_dir);
    }

    watcher.set_monitoring(true);
    Ok(true)
}

fn handle_watcher_result(
    app: &AppHandle,
    latest_pose_arc: &Arc<Mutex<Option<Pose>>>,
    photo_cache_arc: &Arc<Mutex<PhotoPoseCache>>,
    result: Result<PathBuf, ExplorerError>,
) {
    match result {
        Ok(image_path) => {
            let pose = lock_or_err(latest_pose_arc).ok().and_then(|g| *g);
            let now = Utc::now();
            let pose_cached = pose.is_some();

            let cached_photo_count = if let Ok(mut cache) = photo_cache_arc.lock() {
                cache.insert(&image_path, CachedPhotoPose { pose });
                cache.cached_pose_count()
            } else {
                0
            };

            let file_name = image_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();

            let _ = app.emit(
                EVENT_PHOTO_DETECTED,
                PhotoDetectedEvent {
                    path: image_path.to_string_lossy().to_string(),
                    file_name,
                    pose_cached,
                    cached_photo_count,
                    detected_at: now,
                },
            );
            sync_overlay_panel(&app.state::<AppState>());
        }
        Err(err) => {
            let _ = app.emit(EVENT_WATCHER_ERROR, err.to_string());
        }
    }
}
