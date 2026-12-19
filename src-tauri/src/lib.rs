mod api;
mod autoimport;
mod backend;
mod commands;
mod export;
mod hud;
mod hud_settings;
mod import;
mod updater;

use std::time::Duration;

use tauri::{Manager, WindowEvent};
use tauri_plugin_log::{Target, TargetKind};

const MIN_SPLASH_DURATION: Duration = Duration::from_secs(1);
const SPLASH_LOAD_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
struct SplashReady(tokio::sync::Notify);

impl SplashReady {
    async fn after_load(&self) {
        tokio::time::sleep(MIN_SPLASH_DURATION).await;
        self.0.notify_one();
    }
}

const STARTUP_UPDATE_CHECK_DELAY: Duration = Duration::from_secs(3);
// The UI signals readiness as soon as it has loaded (the backend may still be opening). If it never does,
// show the main window anyway so the splash screen cannot stay on top forever.
const SPLASH_FAILSAFE_DELAY: Duration = Duration::from_secs(90);

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(SplashReady::default())
        .on_page_load(|webview, payload| {
            if webview.label() == "splash"
                && matches!(payload.event(), tauri::webview::PageLoadEvent::Finished)
            {
                let app = webview.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    app.state::<SplashReady>().after_load().await;
                });
            }
        })
        .manage(backend::BackendState::default())
        .manage(autoimport::AutoImportState::default())
        .manage(hud::OverlayState::default())
        .manage(hud::EngineState::default())
        .manage(commands::ReplayerState::default())
        .manage(updater::UpdateState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            app.handle().plugin(
                tauri_plugin_log::Builder::new()
                    .level(log::LevelFilter::Info)
                    .targets([
                        Target::new(TargetKind::Stdout),
                        Target::new(TargetKind::Folder {
                            path: backend::logs_dir(&handle),
                            file_name: Some("main".into()),
                        }),
                    ])
                    .build(),
            )?;

            log::info!("--- App Starting ---");
            log::info!("Version: {}", handle.package_info().version);
            log::info!("UserData: {}", backend::data_dir(&handle).display());

            backend::start(&handle);
            autoimport::start(&handle);
            hud::start(&handle);

            let failsafe_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(SPLASH_FAILSAFE_DELAY).await;
                    if failsafe_handle.get_webview_window("splash").is_none() {
                        break;
                    }
                    // A long statistics update shows its progress on the splash: wait for it.
                    if backend::updating_statistics(SPLASH_FAILSAFE_DELAY) {
                        continue;
                    }
                    commands::show_main_window(&failsafe_handle);
                    break;
                }
            });

            // Linux builds are distributed separately; upstream only publishes Windows updates.
            if !cfg!(debug_assertions) && !cfg!(target_os = "linux") {
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(STARTUP_UPDATE_CHECK_DELAY).await;
                    updater::check(handle).await;
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let quits = match window.label() {
                "main" => matches!(event, WindowEvent::Destroyed),
                // The main window is still hidden: closing the splash must not leave an invisible process.
                "splash" => matches!(event, WindowEvent::CloseRequested { .. }),
                _ => false,
            };
            if quits {
                window.app_handle().exit(0);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::backend_request,
            commands::check_server_status,
            commands::import_hand_history,
            commands::export_data,
            commands::save_text_file,
            commands::delete_all_hands,
            commands::set_active_database,
            commands::auto_import_get,
            commands::auto_import_set,
            commands::auto_import_pick_folder,
            commands::hud_settings_get,
            commands::hud_settings_set,
            commands::hud_get_state,
            commands::hud_tables,
            commands::hud_set_heroes,
            commands::hud_associate,
            commands::hud_set_hidden,
            commands::hud_set_panel_rects,
            commands::hud_debug_attach,
            commands::hud_debug_detach,
            commands::open_logs_folder,
            commands::get_app_version,
            commands::frontend_log,
            commands::app_ready,
            commands::open_replayer,
            commands::replayer_get_data,
            commands::check_for_updates,
            commands::download_update,
            commands::quit_and_install,
        ])
        .build(tauri::generate_context!())
        .expect("error while building SpinTracker");

    app.run(|_handle, _event| {});
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn splash_stays_visible_for_at_least_one_second_after_load() {
        let ready = SplashReady::default();
        let start = tokio::time::Instant::now();
        ready.after_load().await;
        assert!(start.elapsed() >= Duration::from_secs(1));
        // A slower main window must still receive the signal.
        assert!(std::pin::pin!(ready.0.notified()).as_mut().enable());
    }
}
