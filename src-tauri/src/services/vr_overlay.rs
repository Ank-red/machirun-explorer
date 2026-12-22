//! Machirun Explorer 向け簡略 SteamVR / OpenVR オーバーレイ統合サービス。
//!
//! 以下の 2 要素のみに絞った簡潔なパネル構成を提供する。
//! 1. **調査中モードの ON/OFF 切替ボタン**（VRChat 写真監視＋OSC 受信を一括制御）
//! 2. **現在地周辺ミニマップ情報**（`toolkit-vr = "2.1"` の `PanelSpec::image` 埋め込みは未接続のため、
//!    VR パネル上では位置・方位・方角バッジおよびフッターミニマップ要約として表現し、
//!    デスクトップ設定画面のプレビュー欄で 2D ミニマップ Canvas を併設表示する）

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};
use toolkit_vr::{
    AppIdentity, BadgeTone, ButtonStyle, OverlayButton, OverlayEvent, OverlayRuntimeStatus,
    PanelSpec, StatusBadge, VrOverlayHandle, VrOverlayManager,
};

use crate::commands::survey::apply_survey_mode_internal;
use crate::error::ExplorerError;
use crate::models::VrOverlayConfig;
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

/// Explorer 固有のアプリ識別情報
pub fn explorer_identity() -> AppIdentity {
    AppIdentity {
        app_id: "machirun-explorer".to_string(),
        display_name: "Machirun Explorer".to_string(),
        short_label: "Explorer".to_string(),
        accent_hex: "#006494".to_string(),
    }
}

/// `AppState` 内に保持する VR オーバーレイ管理サービス
pub struct VrOverlayService {
    config: VrOverlayConfig,
    handle: Option<VrOverlayHandle>,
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
            config: VrOverlayConfig::default(),
            handle: None,
        }
    }

    /// 現在保持しているオーバーレイ設定を返す
    pub fn config(&self) -> VrOverlayConfig {
        self.config.clone()
    }

    /// 設定のみを更新する
    pub fn set_config(&mut self, config: VrOverlayConfig) {
        self.config = config;
    }

    /// 現在のランタイム状態スナップショットを返す
    pub fn status(&self) -> OverlayRuntimeStatus {
        if let Some(handle) = &self.handle {
            return handle.status();
        }
        OverlayRuntimeStatus {
            running: false,
            steamvr_connected: false,
            backend_name: "OpenVR (停止中)".to_string(),
            visible: false,
            is_active_peer: false,
            active_peer_id: None,
            peers: Vec::new(),
            external_conflicts: Vec::new(),
            hovered_button_id: None,
            mount_preset: self.config.mount_preset,
            effective_mount_preset: self.config.mount_preset,
            auto_evaded: false,
            coexistence_mode: self.config.coexistence_mode,
            last_error: None,
            diagnostics_summary: None,
        }
    }

    /// オーバーレイが現在稼働中かどうかを返す
    pub fn is_running(&self) -> bool {
        self.handle.is_some()
    }

    /// 稼働中ハンドルを取り出す
    pub fn take_handle(&mut self) -> Option<VrOverlayHandle> {
        self.handle.take()
    }

    /// 稼働中ハンドルと適用設定を登録する
    pub fn set_running(&mut self, config: VrOverlayConfig, handle: VrOverlayHandle) {
        self.config = config;
        self.handle = Some(handle);
    }

    /// 稼働中であればパネル描画内容を差し替える
    pub fn update_panel_if_running(&self, spec: PanelSpec) {
        if let Some(handle) = &self.handle {
            let _ = handle.update_panel(spec);
        }
    }

    /// 設定を保存し、稼働中であれば即時反映する
    pub fn update_config(
        &mut self,
        config: VrOverlayConfig,
    ) -> Result<OverlayRuntimeStatus, ExplorerError> {
        self.config = config.clone();
        if let Some(handle) = &self.handle {
            handle.update_config(config.to_toolkit())?;
        }
        Ok(self.status())
    }

    /// 同一手上のアクティブピアを切り替える
    pub fn switch_active_peer(&self, target_app_id: String) -> Result<(), ExplorerError> {
        let Some(handle) = &self.handle else {
            return Err(ExplorerError::Overlay(
                "VR オーバーレイが起動していません".to_string(),
            ));
        };
        handle.switch_active_peer(target_app_id)?;
        Ok(())
    }

    /// デスクトップ UI プレビュー用の PNG バイト列を生成する
    pub fn render_preview_png(
        &self,
        fallback_spec: &PanelSpec,
        config_override: Option<VrOverlayConfig>,
    ) -> Result<Vec<u8>, ExplorerError> {
        if config_override.is_none()
            && let Some(handle) = &self.handle
        {
            return Ok(handle.render_preview_png()?);
        }
        let cfg = config_override.unwrap_or_else(|| self.config.clone());
        Ok(VrOverlayManager::render_static_preview(
            fallback_spec,
            &cfg.to_toolkit(),
        )?)
    }
}

/// 現在の `AppState` から簡略化された VR パネル定義を構築する
///
/// ボタンは「調査中モード ON/OFF」の 1 個のみ、バッジは現在地周辺ミニマップ情報のみで構成する。
pub fn build_explorer_panel(state: &AppState) -> PanelSpec {
    let survey_on = state.survey_mode.load(Ordering::SeqCst);
    let is_monitoring = state
        .watcher
        .lock()
        .ok()
        .is_some_and(|guard| guard.is_monitoring());
    let is_osc_listening = state
        .osc
        .lock()
        .ok()
        .is_some_and(|guard| guard.is_listening());
    let latest_pose = state.latest_pose.lock().ok().and_then(|guard| *guard);

    let (osc_value, osc_tone) = if !is_osc_listening {
        ("停止中", BadgeTone::Danger)
    } else if latest_pose.is_some() {
        ("受信中", BadgeTone::Success)
    } else {
        ("待機中", BadgeTone::Warning)
    };

    let (coord_value, heading_value, minimap_note) = match latest_pose {
        Some(p) => {
            let yaw = p.ry.rem_euclid(360.0);
            let cardinal = compass_label(yaw);
            (
                format!("X:{:.1} Z:{:.1}", p.x, p.z),
                format!("{cardinal} ({yaw:.0}°)"),
                format!("周辺ミニマップ: X {:.0} / Z {:.0} {cardinal}", p.x, p.z),
            )
        }
        None => (
            "未取得".to_string(),
            "--".to_string(),
            "周辺ミニマップ: 現在地未受信".to_string(),
        ),
    };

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

/// オーバーレイが稼働中の場合、最新の `AppState` 内容をパネルへ即時反映する
pub fn sync_overlay_panel(state: &AppState) {
    let is_running = state
        .vr_overlay
        .lock()
        .ok()
        .is_some_and(|overlay| overlay.is_running());
    if !is_running {
        return;
    }

    let spec = build_explorer_panel(state);
    if let Ok(overlay) = state.vr_overlay.lock() {
        overlay.update_panel_if_running(spec);
    }
}

/// VR オーバーレイワーカースレッドを起動する
pub fn start_overlay(
    app: &AppHandle,
    state: &AppState,
    config: VrOverlayConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let prev = lock_or_err(&state.vr_overlay)?.take_handle();
    drop(prev);

    let initial_panel = build_explorer_panel(state);
    let identity = explorer_identity();
    let app_for_cb = app.clone();
    let handle =
        VrOverlayManager::start(identity, initial_panel, config.to_toolkit(), move |event| {
            handle_overlay_event(&app_for_cb, event);
        })?;

    let mut overlay = lock_or_err(&state.vr_overlay)?;
    overlay.set_running(config, handle);
    let status = overlay.status();
    drop(overlay);

    let _ = app.emit(EVENT_OVERLAY_STATUS, status.clone());
    Ok(status)
}

/// VR オーバーレイを停止する
pub fn stop_overlay(
    app: &AppHandle,
    state: &AppState,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let prev = lock_or_err(&state.vr_overlay)?.take_handle();
    drop(prev);

    let status = lock_or_err(&state.vr_overlay)?.status();
    let _ = app.emit(EVENT_OVERLAY_STATUS, status.clone());
    Ok(status)
}

/// PNG バイト列をフロントエンド `<img>` 用 Data URL へ変換する
pub fn encode_png_data_url(png_bytes: &[u8]) -> String {
    let b64 = BASE64_STANDARD.encode(png_bytes);
    format!("data:image/png;base64,{b64}")
}

fn compass_label(yaw_deg: f32) -> &'static str {
    let norm = yaw_deg.rem_euclid(360.0);
    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let idx = (((norm + 22.5) / 45.0).floor() as usize) % 8;
    DIRS[idx]
}

fn handle_overlay_event(app: &AppHandle, event: OverlayEvent) {
    match event {
        OverlayEvent::StatusChanged(status) => {
            let _ = app.emit(EVENT_OVERLAY_STATUS, status);
        }
        OverlayEvent::MountPresetChanged { preset } => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = app_clone.state::<AppState>();
                if let Ok(mut overlay) = state.vr_overlay.lock() {
                    let mut cfg = overlay.config();
                    cfg.mount_preset = preset;
                    overlay.set_config(cfg.clone());
                    let _ = app_clone.emit(EVENT_OVERLAY_CONFIG_CHANGED, cfg);
                }
            });
        }
        OverlayEvent::CoexistenceModeChanged { mode } => {
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                let state = app_clone.state::<AppState>();
                if let Ok(mut overlay) = state.vr_overlay.lock() {
                    let mut cfg = overlay.config();
                    cfg.coexistence_mode = mode;
                    overlay.set_config(cfg.clone());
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
                        Ok(_) => {
                            let _ = app_clone.emit(EVENT_SURVEY_REFRESH, ());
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

    #[test]
    fn panel_has_only_single_survey_toggle_button_and_minimap_badges() {
        let state = AppState::new();
        let initial = build_explorer_panel(&state);
        assert_eq!(initial.buttons.len(), 1);
        assert_eq!(initial.buttons[0].id, BTN_TOGGLE_SURVEY_MODE);
        assert_eq!(initial.badges.len(), 4);
        assert!(
            initial
                .footer_note
                .as_deref()
                .is_some_and(|n| n.contains("未受信"))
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
        let active = build_explorer_panel(&state);
        assert_eq!(active.buttons.len(), 1);
        assert!(active.buttons[0].active);
        assert!(active.badges[2].value.contains("12.4"));
        assert!(active.badges[3].value.starts_with('E'));
    }
}
