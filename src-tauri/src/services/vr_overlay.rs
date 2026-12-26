//! Machirun Explorer 向け簡略 `SteamVR` / `OpenVR` オーバーレイ統合サービス。
//!
//! `toolkit-vr` の `OverlayUiConfig` と `VrOverlayManager::start_passive` を用い、
//! パス非含有 IPC 境界と Mutex ロック外でのブロッキング操作（停止・起動・プレビュー描画）によって
//! デッドロック・UI フリーズ・任意パス注入を防止する。

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager};
use toolkit_vr::{
    AppIdentity, BadgeTone, ButtonStyle, OverlayButton, OverlayConfig, OverlayEvent,
    OverlayRuntimeStatus, OverlayUiConfig, PanelSpec, StatusBadge, VrOverlayHandle,
    VrOverlayManager,
};

use crate::commands::survey::apply_survey_mode_internal;
use crate::error::ExplorerError;
use crate::state::{AppState, lock_or_err};

/// VR オーバーレイのランタイム状態変化時に送出するイベント名
pub const EVENT_OVERLAY_STATUS: &str = "explorer://overlay-status";

/// VR 側操作で設定が変わった際に送出するイベント名
pub const EVENT_OVERLAY_CONFIG_CHANGED: &str = "explorer://overlay-config-changed";

/// VR オーバーレイ操作中にエラーが発生した際に送出するイベント名
pub const EVENT_OVERLAY_ERROR: &str = "explorer://overlay-error";

/// VR 側からの調査中モード切替後にフロントエンドへ再同期を促すイベント名
pub const EVENT_SURVEY_REFRESH: &str = "explorer://survey-refresh";

const BTN_TOGGLE_SURVEY_MODE: &str = "toggle_survey_mode";

/// Explorer 固有のアプリ識別情報を返す
pub fn explorer_identity() -> AppIdentity {
    AppIdentity {
        app_id: "machirun-explorer".to_string(),
        display_name: "Machirun Explorer".to_string(),
        short_label: "Explorer".to_string(),
        accent_hex: "#006494".to_string(),
    }
}

/// 停止要求時に Mutex ロック外でハンドルを解放する
pub(crate) fn stop_handle_outside_lock(handle: Option<Arc<VrOverlayHandle>>) {
    if let Some(h) = handle {
        h.stop();
    }
}

/// `AppState` 内に保持する VR オーバーレイ管理サービス
pub struct VrOverlayService {
    config: OverlayConfig,
    desired_running: Arc<AtomicBool>,
    handle: Option<Arc<VrOverlayHandle>>,
}

impl Default for VrOverlayService {
    fn default() -> Self {
        Self::new()
    }
}

impl VrOverlayService {
    /// 停止状態のオーバーレイサービスを生成する
    pub fn new() -> Self {
        Self {
            config: OverlayConfig::default(),
            desired_running: Arc::new(AtomicBool::new(false)),
            handle: None,
        }
    }

    /// 現在のランタイム状態スナップショットを返す（ロック外呼び出し用のクローンまたは待機状態を返す）
    pub fn status(&self) -> OverlayRuntimeStatus {
        if let Some(handle) = &self.handle {
            return handle.status();
        }
        if self.desired_running.load(Ordering::Acquire) {
            OverlayRuntimeStatus::waiting(&self.config)
        } else {
            OverlayRuntimeStatus::stopped(&self.config)
        }
    }

    /// 稼働中ハンドルクローンを返す
    pub(crate) fn cloned_handle(&self) -> Option<Arc<VrOverlayHandle>> {
        self.handle.clone()
    }

    /// 稼働セッションを停止状態へ遷移させてハンドルを取り出す（解放はロック外で行うこと）
    pub fn take_handle_for_stop(&mut self) -> Option<Arc<VrOverlayHandle>> {
        self.desired_running.store(false, Ordering::Release);
        self.handle.take()
    }

    /// 受動待機開始時の UI 設定を適用し、旧ハンドルと起動用設定・フラグを返す
    pub(crate) fn prepare_start(
        &mut self,
        ui_config: OverlayUiConfig,
    ) -> (Option<Arc<VrOverlayHandle>>, OverlayConfig, Arc<AtomicBool>) {
        let prev = self.handle.take();
        self.config.apply_ui_config(ui_config);
        self.config.passive_connect = true;
        self.desired_running.store(true, Ordering::Release);
        (prev, self.config.clone(), Arc::clone(&self.desired_running))
    }
}

fn resolve_pose_badge_texts(
    latest_pose: Option<crate::models::Pose>,
    calibrated_heading: Option<crate::state::CalibratedHeading>,
) -> (String, String, String) {
    match latest_pose {
        Some(p) => {
            let yaw = calibrated_heading
                .filter(|h| h.yaw_deg.is_finite())
                .map_or_else(|| p.ry.rem_euclid(360.0), |h| h.yaw_deg.rem_euclid(360.0));
            let cardinal = compass_label(yaw);
            let note = if calibrated_heading.is_some_and(|h| h.heading_calibrated) {
                "方位自動補正済"
            } else {
                "方位未補正"
            };
            (
                format!("{:.0}, {:.0}", p.x, p.z),
                format!("{cardinal} {yaw:.0}°"),
                note.to_string(),
            )
        }
        None => (
            "未取得".to_string(),
            "--".to_string(),
            "現在地未受信".to_string(),
        ),
    }
}

/// 現在の `AppState` から簡略化された VR パネル定義を構築する
///
/// ボタンは「調査中モード ON/OFF」の 1 個のみ、バッジは現在地周辺情報のみで構成する。
pub fn build_explorer_panel(state: &AppState) -> PanelSpec {
    let survey_on = state.survey_mode.load(Ordering::SeqCst);
    let is_monitoring = state
        .watcher
        .lock()
        .is_ok_and(|guard| guard.is_monitoring());
    let is_osc_listening = state.osc.lock().is_ok_and(|guard| guard.is_listening());
    let latest_pose = state.latest_pose.lock().ok().and_then(|guard| *guard);
    let calibrated_heading = state
        .calibrated_heading
        .lock()
        .ok()
        .and_then(|guard| *guard);

    let (osc_value, osc_tone) = if !is_osc_listening {
        ("停止中", BadgeTone::Danger)
    } else if latest_pose.is_some() {
        ("受信中", BadgeTone::Success)
    } else {
        ("待機中", BadgeTone::Warning)
    };

    let (coord_value, heading_value, minimap_note) =
        resolve_pose_badge_texts(latest_pose, calibrated_heading);

    let subtitle = if survey_on {
        if is_monitoring {
            "調査中（写真監視・OSC 受信中）"
        } else {
            "調査中（OSC 受信中）"
        }
    } else {
        "待機中（調査中モード OFF）"
    }
    .to_string();

    let badges = vec![
        StatusBadge {
            label: "調査モード".to_string(),
            value: if survey_on { "ON" } else { "OFF" }.to_string(),
            tone: if survey_on {
                BadgeTone::Success
            } else {
                BadgeTone::Neutral
            },
        },
        StatusBadge {
            label: "OSC 受信".to_string(),
            value: osc_value.to_string(),
            tone: osc_tone,
        },
        StatusBadge {
            label: "現在位置".to_string(),
            value: coord_value,
            tone: if latest_pose.is_some() {
                BadgeTone::Info
            } else {
                BadgeTone::Neutral
            },
        },
        StatusBadge {
            label: "方位・方角".to_string(),
            value: heading_value,
            tone: if latest_pose.is_some() {
                BadgeTone::Info
            } else {
                BadgeTone::Neutral
            },
        },
    ];

    let buttons = vec![OverlayButton {
        id: BTN_TOGGLE_SURVEY_MODE.to_string(),
        label: if survey_on {
            "調査中モードを OFF にする".to_string()
        } else {
            "調査中モードを ON にする".to_string()
        },
        sub_label: Some(
            if survey_on {
                "写真フォルダ監視・OSC 受信を停止"
            } else {
                "写真フォルダ監視・OSC 受信を開始"
            }
            .to_string(),
        ),
        style: if survey_on {
            ButtonStyle::Warning
        } else {
            ButtonStyle::Primary
        },
        active: survey_on,
        enabled: true,
    }];

    PanelSpec {
        title: "Machirun Explorer".to_string(),
        subtitle,
        accent_hex: "#006494".to_string(),
        badges,
        buttons,
        footer_note: Some(minimap_note),
        image: None,
    }
}

/// オーバーレイが稼働中の場合、最新の `AppState` 内容をロック外でパネルへ即時反映する
pub fn sync_overlay_panel(state: &AppState) {
    let handle = state
        .vr_overlay
        .lock()
        .ok()
        .and_then(|overlay| overlay.cloned_handle());
    let Some(h) = handle else {
        return;
    };
    let spec = build_explorer_panel(state);
    let _ = h.update_panel(spec);
}

/// VR オーバーレイを受動接続モードで開始する（`SteamVR` 未起動時は `toolkit-vr` 単一ワーカーで自動待機）
pub fn start_overlay(
    app: &AppHandle,
    state: &AppState,
    ui_config: OverlayUiConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let spec = build_explorer_panel(state);
    let (prev_handle, start_cfg, desired_flag) = {
        let mut overlay = lock_or_err(&state.vr_overlay)?;
        overlay.prepare_start(ui_config)
    };

    // ロック解放後に旧ハンドル停止・新ハンドル起動を行う
    stop_handle_outside_lock(prev_handle);

    let identity = explorer_identity();
    let app_for_cb = app.clone();
    let desired_for_cb = Arc::clone(&desired_flag);
    let started = match VrOverlayManager::start_passive(identity, spec, start_cfg, move |event| {
        handle_overlay_event(&app_for_cb, &desired_for_cb, event);
    }) {
        Ok(h) => Arc::new(h),
        Err(err) => {
            desired_flag.store(false, Ordering::Release);
            return Err(err.into());
        }
    };

    let (status, superseded) = {
        let mut overlay = lock_or_err(&state.vr_overlay)?;
        if overlay.desired_running.load(Ordering::Acquire) {
            let prev = overlay.handle.replace(Arc::clone(&started));
            let latest_cfg = overlay.config.clone();
            drop(overlay);
            let _ = started.update_config(latest_cfg);
            (started.status(), prev)
        } else {
            (overlay.status(), Some(started))
        }
    };
    stop_handle_outside_lock(superseded);

    let _ = app.emit(EVENT_OVERLAY_STATUS, status.clone());
    Ok(status)
}

/// 稼働中または待機中の VR オーバーレイをロック外で停止する
pub fn stop_overlay(
    app: &AppHandle,
    state: &AppState,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let prev_handle = lock_or_err(&state.vr_overlay)?.take_handle_for_stop();
    stop_handle_outside_lock(prev_handle);

    let status = get_overlay_status(state)?;
    let _ = app.emit(EVENT_OVERLAY_STATUS, status.clone());
    Ok(status)
}

/// 現在の VR オーバーレイ稼働状態をロック外で取得する
pub fn get_overlay_status(state: &AppState) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let (handle, fallback) = {
        let overlay = lock_or_err(&state.vr_overlay)?;
        (
            overlay.cloned_handle(),
            overlay.handle.is_none().then(|| overlay.status()),
        )
    };
    if let Some(h) = handle {
        return Ok(h.status());
    }
    Ok(fallback.unwrap_or_else(|| OverlayRuntimeStatus::stopped(&OverlayConfig::default())))
}

/// VR オーバーレイ設定を更新する（ホスト専用パス項目は保持し、稼働中はロック外で即時反映）
pub fn update_overlay_config(
    state: &AppState,
    ui_config: OverlayUiConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let (handle, toolkit_cfg, fallback_status) = {
        let mut overlay = lock_or_err(&state.vr_overlay)?;
        overlay.config.apply_ui_config(ui_config);
        (
            overlay.cloned_handle(),
            overlay.config.clone(),
            overlay.handle.is_none().then(|| overlay.status()),
        )
    };
    if let Some(h) = handle {
        h.update_config(toolkit_cfg)?;
        return Ok(h.status());
    }
    Ok(fallback_status.unwrap_or_else(|| OverlayRuntimeStatus::stopped(&OverlayConfig::default())))
}

/// VR パネルの現在表示をロック外で PNG Data URL としてレンダリングする
pub fn render_overlay_preview(
    state: &AppState,
    ui_config: Option<OverlayUiConfig>,
) -> Result<String, ExplorerError> {
    let spec = build_explorer_panel(state);
    let (running_handle, static_cfg) = {
        let overlay = lock_or_err(&state.vr_overlay)?;
        if ui_config.is_none()
            && let Some(h) = overlay.cloned_handle()
        {
            (Some(h), None)
        } else {
            let mut cfg = overlay.config.clone();
            if let Some(ui) = ui_config {
                cfg.apply_ui_config(ui);
            }
            (None, Some(cfg))
        }
    };

    // ロックを解放してからプレビュー生成（デッドロック根絶）
    let png_bytes = if let Some(h) = running_handle {
        h.render_preview_png()?
    } else if let Some(cfg) = static_cfg {
        VrOverlayManager::render_static_preview(&spec, &cfg)?
    } else {
        return Err(ExplorerError::Overlay(
            "プレビュー描画対象を取得できませんでした".to_string(),
        ));
    };
    Ok(encode_png_data_url(&png_bytes))
}

/// 同一手に競合する他アプリとのアクティブタブをロック外で切り替える
pub fn switch_overlay_peer(state: &AppState, target_app_id: String) -> Result<(), ExplorerError> {
    let handle = lock_or_err(&state.vr_overlay)?.cloned_handle();
    let Some(h) = handle else {
        return Err(ExplorerError::Overlay(
            "VR オーバーレイが起動していません".to_string(),
        ));
    };
    h.switch_active_peer(target_app_id)?;
    Ok(())
}

/// PNG バイト列をフロントエンド `<img>` 用 Data URL へ変換する
pub fn encode_png_data_url(png_bytes: &[u8]) -> String {
    let b64 = BASE64_STANDARD.encode(png_bytes);
    format!("data:image/png;base64,{b64}")
}

fn compass_label(yaw_deg: f32) -> &'static str {
    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let norm = yaw_deg.rem_euclid(360.0);
    let idx = (((norm + 22.5) / 45.0).floor() as usize) % 8;
    DIRS[idx]
}

fn handle_overlay_event(app: &AppHandle, desired_running: &AtomicBool, event: OverlayEvent) {
    match event {
        OverlayEvent::StatusChanged(status) => {
            // ロック順序逆転によるデッドロックを防ぐため AtomicBool のみを参照する
            if desired_running.load(Ordering::Acquire) {
                let _ = app.emit(EVENT_OVERLAY_STATUS, status);
            }
        }
        OverlayEvent::MountPresetChanged { preset } => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = app_clone.state::<AppState>();
                let ui_cfg = state.vr_overlay.lock().ok().map(|mut overlay| {
                    overlay.config.mount_preset = preset;
                    overlay.config.to_ui_config()
                });
                if let Some(cfg) = ui_cfg {
                    let _ = app_clone.emit(EVENT_OVERLAY_CONFIG_CHANGED, cfg);
                }
            });
        }
        OverlayEvent::CoexistenceModeChanged { mode } => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = app_clone.state::<AppState>();
                let ui_cfg = state.vr_overlay.lock().ok().map(|mut overlay| {
                    overlay.config.coexistence_mode = mode;
                    overlay.config.to_ui_config()
                });
                if let Some(cfg) = ui_cfg {
                    let _ = app_clone.emit(EVENT_OVERLAY_CONFIG_CHANGED, cfg);
                }
            });
        }
        OverlayEvent::ActivePeerChanged { .. } => {}
        OverlayEvent::ButtonPressed { button_id } => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                if button_id == BTN_TOGGLE_SURVEY_MODE {
                    let state = app_clone.state::<AppState>();
                    let next = !state.survey_mode.load(Ordering::SeqCst);
                    match apply_survey_mode_internal(&app_clone, &state, next, None, None).await {
                        Ok(result) => {
                            let _ = app_clone.emit(EVENT_SURVEY_REFRESH, ());
                            if let Some(warning) = result.warning {
                                let _ = app_clone.emit(EVENT_OVERLAY_ERROR, warning);
                            }
                        }
                        Err(err) => {
                            let _ = app_clone.emit(EVENT_OVERLAY_ERROR, err.to_string());
                        }
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Pose;
    use crate::state::CalibratedHeading;

    #[test]
    fn panel_has_only_single_survey_toggle_button_and_compact_badges() {
        let state = AppState::new();
        let initial = build_explorer_panel(&state);
        assert_eq!(initial.buttons.len(), 1);
        assert_eq!(initial.buttons[0].id, BTN_TOGGLE_SURVEY_MODE);
        assert_eq!(initial.badges.len(), 4);
        assert_eq!(initial.footer_note.as_deref(), Some("現在地未受信"));
        assert!(
            initial
                .footer_note
                .as_deref()
                .is_some_and(|n| n.chars().count() <= 12)
        );

        state.survey_mode.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = state.latest_pose.lock() {
            *guard = Some(Pose {
                x: 12.4,
                y: 0.0,
                z: -34.6,
                rx: 0.0,
                ry: 90.0,
                rz: 0.0,
            });
        }
        let uncalibrated = build_explorer_panel(&state);
        assert_eq!(uncalibrated.buttons.len(), 1);
        assert!(uncalibrated.buttons[0].active);
        assert_eq!(uncalibrated.badges[2].value, "12, -35");
        assert_eq!(uncalibrated.badges[3].value, "E 90°");
        assert_eq!(uncalibrated.footer_note.as_deref(), Some("方位未補正"));
        for badge in &uncalibrated.badges {
            assert!(
                badge.value.chars().count() <= 12,
                "バッジ値が 12 文字を超えています: {}",
                badge.value
            );
        }
    }

    #[test]
    fn panel_prefers_calibrated_heading_and_limits_footer_length() {
        let state = AppState::new();
        if let Ok(mut guard) = state.latest_pose.lock() {
            *guard = Some(Pose {
                x: 1234.6,
                y: 0.0,
                z: -5678.2,
                rx: 0.0,
                ry: 90.0,
                rz: 0.0,
            });
        }
        if let Ok(mut guard) = state.calibrated_heading.lock() {
            *guard = Some(CalibratedHeading {
                yaw_deg: 270.4,
                heading_calibrated: true,
                speed_mps: 3.5,
            });
        }

        let calibrated = build_explorer_panel(&state);
        assert_eq!(calibrated.badges[2].value, "1235, -5678");
        assert_eq!(calibrated.badges[3].value, "W 270°");
        assert_eq!(calibrated.footer_note.as_deref(), Some("方位自動補正済"));
        assert!(
            calibrated
                .footer_note
                .as_deref()
                .is_some_and(|n| n.chars().count() <= 12)
        );
        for badge in &calibrated.badges {
            assert!(badge.value.chars().count() <= 12);
        }

        if let Ok(mut guard) = state.calibrated_heading.lock() {
            *guard = Some(CalibratedHeading {
                yaw_deg: 180.0,
                heading_calibrated: false,
                speed_mps: 0.0,
            });
        }
        let uncalibrated_tracker = build_explorer_panel(&state);
        assert_eq!(uncalibrated_tracker.badges[3].value, "S 180°");
        assert_eq!(
            uncalibrated_tracker.footer_note.as_deref(),
            Some("方位未補正")
        );
    }

    #[test]
    fn service_reports_waiting_status_and_preserves_passive_flag() {
        let mut service = VrOverlayService::new();
        assert!(!service.status().running);
        assert!(!service.status().steamvr_connected);

        let (_prev, start_cfg, _flag) = service.prepare_start(OverlayUiConfig::default());
        assert!(start_cfg.passive_connect);
        let waiting = service.status();
        assert!(waiting.running);
        assert!(!waiting.steamvr_connected);

        let _ = service.take_handle_for_stop();
        assert!(!service.status().running);
    }
}
