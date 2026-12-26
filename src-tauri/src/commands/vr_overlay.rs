//! VR オーバーレイ操作用の薄い Tauri コマンド窓口（全コマンド非同期＋ブロッキング隔離）。

use tauri::{AppHandle, Manager, State};
use toolkit_vr::{OverlayRuntimeStatus, OverlayUiConfig};

use crate::error::ExplorerError;
use crate::services::vr_overlay::{
    get_overlay_status, render_overlay_preview, start_overlay, stop_overlay, switch_overlay_peer,
    sync_overlay_panel, update_overlay_config,
};
use crate::state::{AppState, CalibratedHeading, lock_or_err};

async fn run_blocking<T, F>(task: F) -> Result<T, ExplorerError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ExplorerError> + Send + 'static,
{
    tokio::task::spawn_blocking(task).await.map_err(|e| {
        ExplorerError::Overlay(format!("VR オーバーレイ処理の実行に失敗しました: {e}"))
    })?
}

/// `SteamVR` / `OpenVR` オーバーレイを受動接続モードで開始する
#[tauri::command]
pub async fn start_vr_overlay(
    app: AppHandle,
    config: OverlayUiConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        start_overlay(&app, &state, config)
    })
    .await
}

/// 稼働中の VR オーバーレイを停止する
#[tauri::command]
pub async fn stop_vr_overlay(app: AppHandle) -> Result<OverlayRuntimeStatus, ExplorerError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        stop_overlay(&app, &state)
    })
    .await
}

/// 現在の VR オーバーレイ稼働状態を取得する
#[tauri::command]
pub async fn get_vr_overlay_status(app: AppHandle) -> Result<OverlayRuntimeStatus, ExplorerError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        get_overlay_status(&state)
    })
    .await
}

/// VR オーバーレイの動作設定を更新する（ローカルパス項目は型レベルで非受入・稼働中は即時反映）
#[tauri::command]
pub async fn update_vr_overlay_config(
    app: AppHandle,
    config: OverlayUiConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        update_overlay_config(&state, config)
    })
    .await
}

/// VR パネルの現在表示を PNG Data URL としてレンダリングして返す
#[tauri::command]
pub async fn render_vr_overlay_preview(
    app: AppHandle,
    config: Option<OverlayUiConfig>,
) -> Result<String, ExplorerError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        render_overlay_preview(&state, config)
    })
    .await
}

/// 同一手に競合する他アプリとのアクティブタブを切り替える
#[tauri::command]
pub async fn switch_vr_overlay_peer(
    app: AppHandle,
    target_app_id: String,
) -> Result<(), ExplorerError> {
    run_blocking(move || {
        let state = app.state::<AppState>();
        switch_overlay_peer(&state, target_app_id)
    })
    .await
}

/// フロントエンドの自動方位補正済み方位・速度スナップショットを VR パネルへ同期する
#[tauri::command]
pub fn sync_vr_overlay_heading(
    state: State<'_, AppState>,
    heading: Option<CalibratedHeading>,
) -> Result<(), ExplorerError> {
    let normalized = heading.and_then(|h| {
        if !h.yaw_deg.is_finite() || !h.speed_mps.is_finite() {
            return None;
        }
        Some(CalibratedHeading {
            yaw_deg: h.yaw_deg.rem_euclid(360.0),
            heading_calibrated: h.heading_calibrated,
            speed_mps: h.speed_mps.max(0.0),
        })
    });
    *lock_or_err(&state.calibrated_heading)? = normalized;
    sync_overlay_panel(&state);
    Ok(())
}
