//! VR オーバーレイ操作用の薄い Tauri コマンド窓口。

use tauri::{AppHandle, State};
use toolkit_vr::OverlayRuntimeStatus;

use crate::error::ExplorerError;
use crate::models::VrOverlayConfig;
use crate::services::vr_overlay::{
    build_explorer_panel, encode_png_data_url, start_overlay, stop_overlay, sync_overlay_panel,
};
use crate::state::{AppState, CalibratedHeading, lock_or_err};

/// SteamVR / OpenVR オーバーレイを開始する
#[tauri::command]
pub fn start_vr_overlay(
    app: AppHandle,
    state: State<'_, AppState>,
    config: VrOverlayConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    start_overlay(&app, &state, config)
}

/// 稼働中の VR オーバーレイを停止する
#[tauri::command]
pub fn stop_vr_overlay(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    stop_overlay(&app, &state)
}

/// 現在の VR オーバーレイ稼働状態を取得する
#[tauri::command]
pub fn get_vr_overlay_status(
    state: State<'_, AppState>,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    Ok(lock_or_err(&state.vr_overlay)?.status())
}

/// VR オーバーレイの動作設定を更新する（稼働中は即時反映）
#[tauri::command]
pub fn update_vr_overlay_config(
    state: State<'_, AppState>,
    config: VrOverlayConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    lock_or_err(&state.vr_overlay)?.update_config(config)
}

/// VR パネルの現在表示を PNG Data URL としてレンダリングして返す
#[tauri::command]
pub fn render_vr_overlay_preview(
    state: State<'_, AppState>,
    config: Option<VrOverlayConfig>,
) -> Result<String, ExplorerError> {
    let spec = build_explorer_panel(&state);
    let png_bytes = lock_or_err(&state.vr_overlay)?.render_preview_png(&spec, config)?;
    Ok(encode_png_data_url(&png_bytes))
}

/// 同一手に競合する他アプリとのアクティブタブを切り替える
#[tauri::command]
pub fn switch_vr_overlay_peer(
    state: State<'_, AppState>,
    target_app_id: String,
) -> Result<(), ExplorerError> {
    lock_or_err(&state.vr_overlay)?.switch_active_peer(target_app_id)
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
