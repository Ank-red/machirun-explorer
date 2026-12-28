//! Machirun Explorer Tauri v2 バックエンドライブラリエントリ。

mod commands;
mod error;
mod models;
mod services;
mod state;

use state::AppState;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, RunEvent};

/// アプリ終了要求時（同期コンテキスト）にバックグラウンド稼働中の各サービスへ安全に停止を送る
pub(crate) fn shutdown_background_services(app: &AppHandle) {
    let state = app.state::<AppState>();

    state.survey_mode.store(false, Ordering::SeqCst);

    if let Ok(mut watcher) = state.watcher.lock() {
        watcher.set_monitoring(false);
        watcher.stop_watching();
    }

    if let Ok(mut osc) = state.osc.lock()
        && let Some(running) = osc.take_running()
    {
        running.signal_stop();
    }

    if let Ok(mut heading) = state.calibrated_heading.lock() {
        *heading = None;
    }

    let overlay_handle = state
        .vr_overlay
        .lock()
        .ok()
        .and_then(|mut overlay| overlay.take_handle_for_stop());
    services::vr_overlay::stop_handle_outside_lock(overlay_handle);
}

/// アップデート適用直前（非同期コンテキスト）に VR 停止と OSC `Yield`/`Unsub` 送出完了まで待機する
pub(crate) async fn shutdown_background_services_async(app: &AppHandle) {
    let state = app.state::<AppState>();

    state.survey_mode.store(false, Ordering::SeqCst);

    if let Ok(mut watcher) = state.watcher.lock() {
        watcher.set_monitoring(false);
        watcher.stop_watching();
    }

    if let Ok(mut heading) = state.calibrated_heading.lock() {
        *heading = None;
    }

    let overlay_handle = state
        .vr_overlay
        .lock()
        .ok()
        .and_then(|mut overlay| overlay.take_handle_for_stop());
    let _ = tokio::task::spawn_blocking(move || {
        services::vr_overlay::stop_handle_outside_lock(overlay_handle);
    })
    .await;

    let osc_running = state.osc.lock().ok().and_then(|mut osc| osc.take_running());
    if let Some(running) = osc_running {
        running.stop().await;
    }
}

/// Tauri アプリケーションを初期化して起動する
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    match tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::new())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event
                && window.label() == "main"
            {
                shutdown_background_services(window.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::survey::get_default_paths,
            commands::survey::open_directory,
            commands::survey::open_report_pdf,
            commands::survey::get_survey_status,
            commands::survey::set_survey_mode,
            commands::survey::list_vrchat_photos,
            commands::survey::get_photo_preview,
            commands::survey::create_report,
            commands::survey::list_local_reports,
            commands::osc::start_osc,
            commands::osc::stop_osc,
            commands::osc::get_osc_status,
            commands::osc::get_shared_osc_config,
            commands::osc::save_shared_osc_config,
            commands::vr_overlay::start_vr_overlay,
            commands::vr_overlay::stop_vr_overlay,
            commands::vr_overlay::get_vr_overlay_status,
            commands::vr_overlay::update_vr_overlay_config,
            commands::vr_overlay::render_vr_overlay_preview,
            commands::vr_overlay::switch_vr_overlay_peer,
            commands::vr_overlay::sync_vr_overlay_heading,
            commands::updater::check_update_with_endpoint,
            commands::updater::install_update_with_endpoint,
        ])
        .build(tauri::generate_context!())
    {
        Ok(app) => {
            app.run(|app_handle, event| {
                if matches!(event, RunEvent::ExitRequested { .. } | RunEvent::Exit) {
                    shutdown_background_services(app_handle);
                }
            });
        }
        Err(err) => {
            eprintln!("Tauri アプリケーションのビルドに失敗しました: {err}");
        }
    }
}
