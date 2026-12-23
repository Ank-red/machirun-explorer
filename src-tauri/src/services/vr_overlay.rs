//! Machirun Explorer 向け簡略 SteamVR / OpenVR オーバーレイ統合サービス。
//!
//! 以下の 2 要素のみに絞った簡潔なパネル構成を提供する。
//! 1. **調査中モードの ON/OFF 切替ボタン**（VRChat 写真監視＋OSC 受信を一括制御）
//! 2. **現在地周辺ミニマップ情報**（`toolkit-vr = "2.2"` の `PanelSpec::image` 埋め込みは未接続のため、
//!    VR パネル上では位置・方位・方角バッジおよびフッターミニマップ要約として表現し、
//!    デスクトップ設定画面のプレビュー欄で 2D ミニマップ Canvas を併設表示する）

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use toolkit_vr::{
    AppIdentity, BadgeTone, ButtonStyle, OverlayButton, OverlayEvent, OverlayRuntimeStatus,
    PanelSpec, StatusBadge, VrOverlayHandle, VrOverlayManager,
};

use crate::commands::survey::apply_survey_mode_internal;
use crate::error::ExplorerError;
use crate::models::VrOverlayConfig;
use crate::state::{AppState, lock_or_err};

/// SteamVR プロセス (`vrserver`) の受動監視間隔
const STEAMVR_WATCH_INTERVAL: Duration = Duration::from_millis(1500);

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

/// SteamVR コアプロセス (`vrserver.exe`) の稼働を受動検出する（Windows）
#[cfg(target_os = "windows")]
pub(crate) fn is_steamvr_server_running() -> bool {
    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const INVALID_HANDLE_VALUE: *mut core::ffi::c_void = (-1isize) as *mut core::ffi::c_void;
    const MAX_PATH: usize = 260;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; MAX_PATH],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut core::ffi::c_void;
        fn Process32FirstW(h_snapshot: *mut core::ffi::c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(h_snapshot: *mut core::ffi::c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(h_object: *mut core::ffi::c_void) -> i32;
    }

    // SAFETY: 正しい構造体サイズを設定したバッファを Toolhelp32 API へ渡し、取得したハンドルを必ず解放する。
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot.is_null() || snapshot == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut entry = ProcessEntry32W {
            dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0u16; MAX_PATH],
        };

        let mut found = false;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let nul_pos = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(MAX_PATH);
                let name = String::from_utf16_lossy(&entry.sz_exe_file[..nul_pos]);
                if name.eq_ignore_ascii_case("vrserver.exe") {
                    found = true;
                    break;
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }

        let _ = CloseHandle(snapshot);
        found
    }
}

/// SteamVR コアプロセス (`vrserver`) の稼働を `/proc` から受動検出する（Linux）
#[cfg(target_os = "linux")]
pub(crate) fn is_steamvr_server_running() -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(pid_str) = file_name.to_str() else {
            continue;
        };
        if !pid_str.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        if let Ok(comm) = std::fs::read_to_string(entry.path().join("comm"))
            && comm.trim() == "vrserver"
        {
            return true;
        }
    }
    false
}

/// 非対応 OS では常に SteamVR 未起動として扱う
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub(crate) fn is_steamvr_server_running() -> bool {
    false
}

/// SteamVR 起動・終了を受動監視するバックグラウンドウォッチャー
pub struct VrOverlayWatcher {
    stop_tx: mpsc::Sender<()>,
    join_handle: Option<thread::JoinHandle<()>>,
}

impl VrOverlayWatcher {
    /// 監視スレッドへ停止を通知して安全に終了を待機する（ロック外で呼ぶこと）
    pub fn stop(mut self) {
        let _ = self.stop_tx.send(());
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

/// `AppState` 内に保持する VR オーバーレイ管理サービス
pub struct VrOverlayService {
    config: VrOverlayConfig,
    desired_running: bool,
    handle: Option<VrOverlayHandle>,
    watcher: Option<VrOverlayWatcher>,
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
            desired_running: false,
            handle: None,
            watcher: None,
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
            running: self.desired_running,
            steamvr_connected: false,
            backend_name: if self.desired_running {
                "OpenVR (SteamVR 起動待ち)".to_string()
            } else {
                "OpenVR (停止中)".to_string()
            },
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
            last_error: self.desired_running.then(|| {
                "SteamVR が起動すると自動で接続します（強制起動は行いません）".to_string()
            }),
            diagnostics_summary: None,
        }
    }

    /// オーバーレイが現在稼働中（SteamVR 起動待ち含む）かどうかを返す
    pub fn is_running(&self) -> bool {
        self.desired_running || self.handle.is_some()
    }

    /// 稼働中ハンドルを取り出す
    pub fn take_handle(&mut self) -> Option<VrOverlayHandle> {
        self.handle.take()
    }

    /// 稼働セッション（監視スレッド・ハンドル）を停止状態へ遷移させて取り出す
    pub fn take_session(&mut self) -> (Option<VrOverlayWatcher>, Option<VrOverlayHandle>) {
        self.desired_running = false;
        (self.watcher.take(), self.handle.take())
    }

    /// 受動待機開始時の設定と実行希望フラグをセットする
    fn begin_desired_session(&mut self, config: VrOverlayConfig) {
        self.config = config;
        self.desired_running = true;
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

    let (coord_value, heading_value, minimap_note) = match latest_pose {
        Some(p) => {
            let yaw = calibrated_heading
                .filter(|h| h.yaw_deg.is_finite())
                .map(|h| h.yaw_deg.rem_euclid(360.0))
                .unwrap_or_else(|| p.ry.rem_euclid(360.0));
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

fn try_attach_openvr_handle(
    app: &AppHandle,
    state: &AppState,
) -> Result<Option<OverlayRuntimeStatus>, ExplorerError> {
    let cfg = {
        let overlay = lock_or_err(&state.vr_overlay)?;
        if !overlay.desired_running || overlay.handle.is_some() {
            return Ok(None);
        }
        overlay.config()
    };

    let initial_panel = build_explorer_panel(state);
    let identity = explorer_identity();
    let app_for_cb = app.clone();
    let handle =
        VrOverlayManager::start(identity, initial_panel, cfg.to_toolkit(), move |event| {
            handle_overlay_event(&app_for_cb, event);
        })?;

    let mut overlay = lock_or_err(&state.vr_overlay)?;
    if !overlay.desired_running || overlay.handle.is_some() {
        drop(overlay);
        drop(handle);
        return Ok(None);
    }
    overlay.handle = Some(handle);
    Ok(Some(overlay.status()))
}

fn detach_openvr_handle_if_needed(state: &AppState) -> Option<OverlayRuntimeStatus> {
    let prev = {
        let mut overlay = state.vr_overlay.lock().ok()?;
        overlay.take_handle()?
    };
    drop(prev);
    state.vr_overlay.lock().ok().map(|overlay| overlay.status())
}

fn spawn_steamvr_watcher(app: AppHandle) -> VrOverlayWatcher {
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let join_handle = thread::spawn(move || {
        loop {
            match stop_rx.recv_timeout(STEAMVR_WATCH_INTERVAL) {
                Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }

            let state = app.state::<AppState>();
            let (desired, attached) = match state.vr_overlay.lock() {
                Ok(overlay) => (overlay.desired_running, overlay.handle.is_some()),
                Err(_) => break,
            };
            if !desired {
                break;
            }

            let steamvr_up = is_steamvr_server_running();
            if steamvr_up && !attached {
                match try_attach_openvr_handle(&app, &state) {
                    Ok(Some(status)) => {
                        let _ = app.emit(EVENT_OVERLAY_STATUS, status);
                    }
                    Ok(None) => {}
                    Err(err) => {
                        let _ = app.emit(EVENT_OVERLAY_ERROR, err.to_string());
                    }
                }
            } else if !steamvr_up
                && attached
                && let Some(status) = detach_openvr_handle_if_needed(&state)
            {
                let _ = app.emit(EVENT_OVERLAY_STATUS, status);
            }
        }
    });

    VrOverlayWatcher {
        stop_tx,
        join_handle: Some(join_handle),
    }
}

/// VR オーバーレイを開始する（SteamVR 未起動時は受動待機）
pub fn start_overlay(
    app: &AppHandle,
    state: &AppState,
    config: VrOverlayConfig,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let prev_session = lock_or_err(&state.vr_overlay)?.take_session();
    if let Some(watcher) = prev_session.0 {
        watcher.stop();
    }
    drop(prev_session.1);

    lock_or_err(&state.vr_overlay)?.begin_desired_session(config);

    if is_steamvr_server_running() {
        try_attach_openvr_handle(app, state)?;
    }

    let watcher = spawn_steamvr_watcher(app.clone());
    let mut overlay = lock_or_err(&state.vr_overlay)?;
    overlay.watcher = Some(watcher);
    let status = overlay.status();
    drop(overlay);

    let _ = app.emit(EVENT_OVERLAY_STATUS, status.clone());
    Ok(status)
}

/// 稼働中または待機中の VR オーバーレイを停止する
pub fn stop_overlay(
    app: &AppHandle,
    state: &AppState,
) -> Result<OverlayRuntimeStatus, ExplorerError> {
    let prev_session = lock_or_err(&state.vr_overlay)?.take_session();
    if let Some(watcher) = prev_session.0 {
        watcher.stop();
    }
    drop(prev_session.1);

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
            let should_emit = app
                .state::<AppState>()
                .vr_overlay
                .lock()
                .ok()
                .is_some_and(|overlay| overlay.desired_running && overlay.handle.is_some());
            if should_emit {
                let _ = app.emit(EVENT_OVERLAY_STATUS, status);
            }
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
    fn service_reports_waiting_status_when_desired_without_steamvr_handle() {
        let mut service = VrOverlayService::new();
        assert!(!service.status().running);
        assert!(!service.status().steamvr_connected);

        service.begin_desired_session(VrOverlayConfig::default());
        let waiting = service.status();
        assert!(waiting.running);
        assert!(!waiting.steamvr_connected);
        assert_eq!(waiting.backend_name, "OpenVR (SteamVR 起動待ち)");
        assert!(waiting.last_error.is_some());
    }
}
