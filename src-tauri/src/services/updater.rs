//! ソフトウェア自動更新（`tauri-plugin-updater`）サービス。
//!
//! 検証・ロック・進捗追跡の共通ロジックは `toolkit_vr::updater` へ委譲し、
//! 本モジュールは Tauri プラグイン呼び出しと `ExplorerError` 変換のみを担う。

use crate::error::ExplorerError;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Url};
use tauri_plugin_updater::UpdaterExt;
use toolkit_vr::updater::{
    DEFAULT_UNKNOWN_TOTAL_INTERVAL_BYTES, UpdateProgressTracker, acquire_global_install_lock,
    format_install_failure_error, should_relaunch_after_install,
    validate_github_release_update_url, verify_expected_version,
};

pub use toolkit_vr::updater::{UpdateCheckInfo, UpdateInstallResult};

/// アップデートダウンロード進捗をフロントエンドへ通知するイベント名
pub const EVENT_UPDATE_PROGRESS: &str = "explorer://update-progress";

/// 更新取得先として許可する GitHub リポジトリ識別子
const ALLOWED_REPO_SLUG: &str = "Ank-red/machirun-explorer";

/// 指定エンドポイント URL を検証し、公式リポジトリの `latest.json` のみ許可する
pub fn parse_allowed_update_url(endpoint: &str) -> Result<Url, ExplorerError> {
    let validated = validate_github_release_update_url(endpoint, ALLOWED_REPO_SLUG)
        .map_err(ExplorerError::Updater)?;
    Url::parse(&validated)
        .map_err(|e| ExplorerError::Updater(format!("更新エンドポイント URL が不正です: {e}")))
}

/// 指定エンドポイントで最新アップデートの有無を確認する
pub async fn check_update_with_endpoint(
    app: AppHandle,
    endpoint: String,
) -> Result<UpdateCheckInfo, ExplorerError> {
    let url = parse_allowed_update_url(&endpoint)?;
    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|e| ExplorerError::Updater(format!("アップデータ設定の構築に失敗しました: {e}")))?
        .build()
        .map_err(|e| ExplorerError::Updater(format!("アップデータの初期化に失敗しました: {e}")))?;

    let current_version = app.package_info().version.to_string();
    let update = updater
        .check()
        .await
        .map_err(|e| ExplorerError::Updater(format!("更新確認に失敗しました: {e}")))?;

    match update {
        Some(info) => Ok(UpdateCheckInfo {
            available: true,
            current_version,
            version: Some(info.version),
            body: info.body,
            date: info.date.map(|d| d.to_string()),
        }),
        None => Ok(UpdateCheckInfo {
            available: false,
            current_version,
            version: None,
            body: None,
            date: None,
        }),
    }
}

/// 指定エンドポイントの更新を照合・ダウンロード完了後にバックグラウンド停止し適用する
pub async fn install_update_with_endpoint(
    app: AppHandle,
    endpoint: String,
    expected_version: String,
) -> Result<UpdateInstallResult, ExplorerError> {
    let _guard = acquire_global_install_lock().map_err(ExplorerError::Updater)?;
    let url = parse_allowed_update_url(&endpoint)?;
    let updater = app
        .updater_builder()
        .endpoints(vec![url])
        .map_err(|e| ExplorerError::Updater(format!("アップデータ設定の構築に失敗しました: {e}")))?
        .build()
        .map_err(|e| ExplorerError::Updater(format!("アップデータの初期化に失敗しました: {e}")))?;

    let Some(update) = updater
        .check()
        .await
        .map_err(|e| ExplorerError::Updater(format!("更新情報の再取得に失敗しました: {e}")))?
    else {
        return Err(ExplorerError::Updater(
            "適用可能な更新が見つかりませんでした".to_string(),
        ));
    };

    verify_expected_version(&expected_version, &update.version).map_err(ExplorerError::Updater)?;

    let tracker = Arc::new(UpdateProgressTracker::new(
        DEFAULT_UNKNOWN_TOTAL_INTERVAL_BYTES,
    ));
    let dl_tracker = Arc::clone(&tracker);
    let progress_app = app.clone();
    let finish_tracker = Arc::clone(&tracker);
    let finish_app = app.clone();

    let bytes = update
        .download(
            move |chunk_len, content_len| {
                if let Some(event) = dl_tracker.on_chunk(chunk_len, content_len) {
                    let _ = progress_app.emit(EVENT_UPDATE_PROGRESS, event);
                }
            },
            move || {
                let _ = finish_app.emit(EVENT_UPDATE_PROGRESS, finish_tracker.on_finish());
            },
        )
        .await
        .map_err(|e| {
            ExplorerError::Updater(format!("アップデートのダウンロードに失敗しました: {e}"))
        })?;

    crate::shutdown_background_services_async(&app).await;

    update
        .install(bytes)
        .map_err(|e| ExplorerError::Updater(format_install_failure_error(e)))?;

    Ok(UpdateInstallResult {
        should_relaunch: should_relaunch_after_install(),
    })
}

#[cfg(test)]
mod tests {
    use super::parse_allowed_update_url;

    #[test]
    fn allows_valid_stable_and_prerelease_urls() {
        assert!(
            parse_allowed_update_url(
                "https://github.com/Ank-red/machirun-explorer/releases/latest/download/latest.json"
            )
            .is_ok()
        );
        assert!(
            parse_allowed_update_url(
                "https://github.com/Ank-red/machirun-explorer/releases/download/v1.0.0-pre.1/latest.json"
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_foreign_repo_and_traversal_urls() {
        assert!(
            parse_allowed_update_url(
                "https://github.com/Ank-red/machirun-driver/releases/latest/download/latest.json"
            )
            .is_err()
        );
        assert!(
            parse_allowed_update_url(
                "https://github.com/Ank-red/machirun-explorer/releases/%2e%2e/evil/latest.json"
            )
            .is_err()
        );
    }
}
