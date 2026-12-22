//! ローカルループバック OSC Read-Only 受信制御の Tauri コマンド窓口。

use crate::error::ExplorerError;
use crate::models::{OscConfig, OscStatus};
use crate::services::osc::{EVENT_OSC_POSE, spawn_osc_listener, validate_osc_config};
use crate::services::vr_overlay::sync_overlay_panel;
use crate::state::{AppState, lock_or_err};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};

/// 指定設定で VRChat OSC の UDP 受信を開始（または再起動）する
#[tauri::command]
pub async fn start_osc(
    app: AppHandle,
    state: State<'_, AppState>,
    config: OscConfig,
) -> Result<OscStatus, ExplorerError> {
    start_osc_internal(&app, &state, config).await
}

/// デスクトップ・VR オーバーレイ共通の OSC 受信開始処理
pub async fn start_osc_internal(
    app: &AppHandle,
    state: &AppState,
    config: OscConfig,
) -> Result<OscStatus, ExplorerError> {
    let config = validate_osc_config(config)?;

    let previous = lock_or_err(&state.osc)?.take_running();
    if let Some(running) = previous {
        running.stop().await;
    }

    let app_handle = app.clone();
    let running = match spawn_osc_listener(
        &config,
        Arc::clone(&state.latest_pose),
        Arc::clone(&state.last_pose_received_at),
        move |event| {
            let _ = app_handle.emit(EVENT_OSC_POSE, event);
            sync_overlay_panel(&app_handle.state::<AppState>());
        },
    )
    .await
    {
        Ok(running) => running,
        Err(err) => {
            if matches!(err, ExplorerError::OscConflict(_))
                && let Ok(mut osc) = state.osc.lock()
            {
                osc.set_conflict(config);
            }
            sync_overlay_panel(state);
            return Err(err);
        }
    };

    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = *lock_or_err(&state.last_pose_received_at)?;

    let mut osc = lock_or_err(&state.osc)?;
    osc.set_running(config, running);
    let status = osc.status(latest_pose, last_received_at);
    drop(osc);
    sync_overlay_panel(state);
    Ok(status)
}

/// VRChat OSC の UDP 受信を停止し、受信ポートを解放する
#[tauri::command]
pub async fn stop_osc(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError> {
    stop_osc_internal(&state).await
}

/// デスクトップ・VR オーバーレイ共通の OSC 受信停止処理
pub async fn stop_osc_internal(state: &AppState) -> Result<OscStatus, ExplorerError> {
    let previous = lock_or_err(&state.osc)?.take_running();
    if let Some(running) = previous {
        running.stop().await;
    }

    *lock_or_err(&state.calibrated_heading)? = None;
    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = *lock_or_err(&state.last_pose_received_at)?;
    let status = lock_or_err(&state.osc)?.status(latest_pose, last_received_at);
    sync_overlay_panel(state);
    Ok(status)
}

/// 現在の OSC 受信ステータスと最新座標を取得する
#[tauri::command]
pub fn get_osc_status(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError> {
    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = *lock_or_err(&state.last_pose_received_at)?;
    let osc = lock_or_err(&state.osc)?;
    Ok(osc.status(latest_pose, last_received_at))
}
