//! Shared update flow. The package and its release must always travel together.
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::Update;
#[cfg(not(target_os = "linux"))]
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::Mutex;

#[cfg(target_os = "linux")]
mod linux;

const STATUS_EVENT: &str = "update-status";

struct Pending {
    update: Update,
    bytes: Option<Vec<u8>>,
}

#[derive(Default)]
pub struct UpdateState {
    pending: Mutex<Option<Pending>>,
    checked: AtomicBool,
}

fn emit(app: &AppHandle, payload: Value) {
    if let Err(err) = app.emit(STATUS_EVENT, payload) {
        log::error!("[Updater] Cannot send status: {err}");
    }
}

fn failure(app: &AppHandle, stage: &str, err: impl std::fmt::Display) {
    log::error!("[Updater] {stage}: {err}");
    emit(app, json!({ "status": "error", "error": stage }));
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CheckSource {
    Startup,
    Manual,
}

pub async fn check(app: AppHandle, source: CheckSource) {
    let state = app.state::<UpdateState>();
    let Ok(mut pending) = state.pending.try_lock() else { return };
    // A manual check during the startup delay already covers this launch.
    if source == CheckSource::Startup && state.checked.load(Ordering::Relaxed) {
        return;
    }
    if pending.as_ref().is_some_and(|p| p.bytes.is_some()) {
        return;
    }
    state.checked.store(true, Ordering::Relaxed);
    emit(&app, json!({ "status": "checking" }));
    #[cfg(target_os = "linux")]
    let result = linux::check(&app).await;
    #[cfg(not(target_os = "linux"))]
    let result = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(err) => Err(err),
    };

    match result {
        Ok(Some(update)) => {
            let payload = json!({
                "status": "available",
                "version": update.version,
                "releaseNotes": update.body,
            });
            *pending = Some(Pending { update, bytes: None });
            emit(&app, payload);
        }
        Ok(None) => {
            log::info!("[Updater] No newer stable release");
            *pending = None;
            emit(&app, json!({ "status": "not-available" }));
        }
        Err(err) => {
            #[cfg(target_os = "linux")]
            let stage = linux::check_failure(source, |url| {
                use tauri_plugin_opener::OpenerExt;
                app.opener().open_url(url, None::<&str>)
            });
            #[cfg(not(target_os = "linux"))]
            let stage = "check";
            failure(&app, stage, err);
        }
    }
}

pub async fn download(app: AppHandle) {
    let state = app.state::<UpdateState>();
    let Ok(mut pending) = state.pending.try_lock() else { return };
    let Some(pending) = pending.as_mut() else {
        return failure(&app, "download", "No update available");
    };
    if pending.bytes.is_some() {
        return;
    }
    emit(&app, json!({ "status": "downloading", "progress": { "percent": 0 } }));
    let mut received: u64 = 0;
    let mut last_percent = 0;
    let result = pending.update.download(
        |chunk, total| {
            received += chunk as u64;
            let percent = total.filter(|&t| t > 0).map_or(0, |t| (received * 100 / t).min(100));
            if percent != last_percent {
                last_percent = percent;
                emit(&app, json!({ "status": "downloading", "progress": { "percent": percent } }));
            }
        },
        || {},
    ).await;
    match result {
        Ok(bytes) => {
            pending.bytes = Some(bytes);
            emit(&app, json!({ "status": "downloaded", "version": pending.update.version }));
        }
        Err(err) => failure(&app, "download", err),
    }
}

pub fn install(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<UpdateState>();
    let pending = state.pending.try_lock().map_err(|_| "Update in progress")?;
    let pending = pending.as_ref().ok_or("No update available")?;
    let bytes = pending.bytes.as_ref().ok_or("Update not downloaded")?;
    #[cfg(target_os = "linux")]
    let result = linux::install(app, &pending.update, bytes);
    #[cfg(not(target_os = "linux"))]
    let result = pending.update.install(bytes);
    if let Err(err) = result {
        failure(app, "install", &err);
        return Err(err.to_string());
    }
    app.restart();
}
