//! ローカルループバック OSC Read-Only 受信制御（`OSCQuery` 自動割当／共有リレー）の Tauri コマンド窓口。

use crate::error::ExplorerError;
use crate::models::{OscConfig, OscStatus};
use crate::services::osc::{
    DEFAULT_APP_ID, EVENT_OSC_POSE, EVENT_OSC_STATUS, map_relay_error, spawn_osc_listener,
    validate_osc_config,
};
use crate::services::vr_overlay::sync_overlay_panel;
use crate::state::{AppState, lock_or_err};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager, State};

/// 指定設定で `VRChat` OSC の UDP 受信を開始（または再起動）する
#[tauri::command]
pub async fn start_osc(
    app: AppHandle,
    state: State<'_, AppState>,
    config: OscConfig,
) -> Result<OscStatus, ExplorerError> {
    start_osc_internal(&app, &state, config).await
}

/// エコシステム共有の OSC 受信設定を読み込んで返す
#[tauri::command]
pub fn get_shared_osc_config(state: State<'_, AppState>) -> Result<OscConfig, ExplorerError> {
    let mut osc = lock_or_err(&state.osc)?;
    Ok(osc.reload_shared_config())
}

/// エコシステム共有の OSC 受信設定を検証のうえ保存する
#[tauri::command]
pub async fn save_shared_osc_config(
    state: State<'_, AppState>,
    config: OscConfig,
) -> Result<OscConfig, ExplorerError> {
    let validated = validate_osc_config(config)?;
    let saved = lock_or_err(&state.osc)?.save_shared_config(&validated)?;
    Ok(saved)
}

/// デスクトップ・VR オーバーレイ共通の OSC 受信開始処理
pub(crate) async fn start_osc_internal(
    app: &AppHandle,
    state: &AppState,
    config: OscConfig,
) -> Result<OscStatus, ExplorerError> {
    let config = validate_osc_config(config)?;

    let (my_session, previous) = {
        let mut osc = lock_or_err(&state.osc)?;
        let _ = osc.save_shared_config(&config)?;
        let session = state
            .osc_session_id
            .fetch_add(1, Ordering::SeqCst)
            .wrapping_add(1);
        (session, osc.take_running())
    };
    if let Some(running) = previous {
        running.stop().await;
    }

    let app_for_pose = app.clone();
    let app_for_role = app.clone();
    let session_for_pose = Arc::clone(&state.osc_session_id);
    let session_for_role = Arc::clone(&state.osc_session_id);

    let (handle, initial_role, runtime) = match spawn_osc_listener(
        &config,
        DEFAULT_APP_ID,
        state.shared_pose_state(),
        move |event| {
            if session_for_pose.load(Ordering::SeqCst) != my_session {
                return;
            }
            let _ = app_for_pose.emit(EVENT_OSC_POSE, event);
            sync_overlay_panel(&app_for_pose.state::<AppState>());
        },
        move |next_role| {
            if session_for_role.load(Ordering::SeqCst) != my_session {
                return;
            }
            let st = app_for_role.state::<AppState>();
            let snapshot = if let Ok(mut osc) = st.osc.lock() {
                if st.osc_session_id.load(Ordering::SeqCst) == my_session {
                    osc.set_relay_role(next_role);
                    let pose = st.latest_pose.lock().ok().and_then(|g| *g);
                    let ts = st.last_pose_received_at().ok().flatten();
                    Some(osc.status(pose, ts))
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(status) = snapshot {
                let _ = app_for_role.emit(EVENT_OSC_STATUS, status);
            }
            sync_overlay_panel(&st);
        },
    )
    .await
    {
        Ok(res) => res,
        Err(err) => {
            let is_conflict = err.is_port_conflict();
            let app_err = map_relay_error(err);
            if is_conflict
                && state.osc_session_id.load(Ordering::SeqCst) == my_session
                && let Ok(mut osc) = state.osc.lock()
            {
                osc.set_conflict(config);
                let pose = state.latest_pose.lock().ok().and_then(|g| *g);
                let ts = state.last_pose_received_at().ok().flatten();
                let _ = app.emit(EVENT_OSC_STATUS, osc.status(pose, ts));
            }
            sync_overlay_panel(state);
            return Err(app_err);
        }
    };

    if state.osc_session_id.load(Ordering::SeqCst) != my_session {
        handle.stop().await;
        let latest_pose = *lock_or_err(&state.latest_pose)?;
        let last_received_at = state.last_pose_received_at()?;
        return Ok(lock_or_err(&state.osc)?.status(latest_pose, last_received_at));
    }

    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = state.last_pose_received_at()?;

    let mut osc = lock_or_err(&state.osc)?;
    osc.set_running(config, handle, initial_role, runtime);
    let status = osc.status(latest_pose, last_received_at);
    drop(osc);
    let _ = app.emit(EVENT_OSC_STATUS, status.clone());
    sync_overlay_panel(state);
    Ok(status)
}

/// `VRChat` OSC の UDP 受信を停止し、受信ポートを解放する
#[tauri::command]
pub async fn stop_osc(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<OscStatus, ExplorerError> {
    stop_osc_internal(Some(&app), &state).await
}

/// デスクトップ・VR オーバーレイ共通の OSC 受信停止処理
pub(crate) async fn stop_osc_internal(
    app: Option<&AppHandle>,
    state: &AppState,
) -> Result<OscStatus, ExplorerError> {
    let previous = {
        let mut osc = lock_or_err(&state.osc)?;
        state.osc_session_id.fetch_add(1, Ordering::SeqCst);
        osc.take_running()
    };
    if let Some(running) = previous {
        running.stop().await;
    }

    *lock_or_err(&state.calibrated_heading)? = None;
    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = state.last_pose_received_at()?;
    let status = lock_or_err(&state.osc)?.status(latest_pose, last_received_at);
    if let Some(app_handle) = app {
        let _ = app_handle.emit(EVENT_OSC_STATUS, status.clone());
    }
    sync_overlay_panel(state);
    Ok(status)
}

/// 現在の OSC 受信ステータスと最新座標を取得する
#[tauri::command]
pub fn get_osc_status(state: State<'_, AppState>) -> Result<OscStatus, ExplorerError> {
    let latest_pose = *lock_or_err(&state.latest_pose)?;
    let last_received_at = state.last_pose_received_at()?;
    let osc = lock_or_err(&state.osc)?;
    Ok(osc.status(latest_pose, last_received_at))
}
