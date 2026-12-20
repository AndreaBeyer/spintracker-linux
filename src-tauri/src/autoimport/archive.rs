//! Native directory policy, progress and recycling for the daily Betclic job.
use super::{active_settings, detect_folders, is_zip, load_config, DatabaseSettings, WatchedFolder, HANDS_IMPORTED_EVENT};
use crate::backend::BackendState;
use serde_json::{json, Value};
use spintracker_core::services::{betclic_zip::{archive_source, ArchiveReport}, list_import_files};
use spintracker_core::Error;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager};

/// Also excludes settings changes, database switches and the legacy ZIP worker.
pub(crate) static JOB: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn root_for(settings: &DatabaseSettings, watched: &[WatchedFolder]) -> Result<PathBuf, &'static str> {
    let path = Path::new(&settings.archive_folder);
    if !path.is_absolute() || !path.is_dir() {
        return Err("archiveMissing");
    }
    let root = path.canonicalize().map_err(|_| "archiveMissing")?;
    for folder in watched {
        let path = Path::new(&folder.path);
        if path.is_dir() {
            let input = path.canonicalize().map_err(|_| "inputMissing")?;
            if root.starts_with(&input) || input.starts_with(&root) {
                return Err("overlap");
            }
        }
    }
    Ok(root)
}

pub(super) fn validate_settings(app: &AppHandle, settings: &DatabaseSettings) -> Result<PathBuf, &'static str> {
    let mut watched = detect_folders(app);
    watched.extend(settings.folders.iter().cloned());
    for other in load_config(app).databases.into_values() {
        watched.extend(other.folders);
    }
    root_for(settings, &watched)
}

#[cfg(target_os = "linux")]
fn trash(path: &Path) -> spintracker_core::Result<()> {
    let status = std::process::Command::new("gio").arg("trash").arg("--").arg(path).status()?;
    if !status.success() || path.try_exists()? {
        return Err(Error::Message("Trash failed".into()));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn trash(_: &Path) -> spintracker_core::Result<()> {
    Err(Error::Message("Recycling unavailable".into()))
}

fn daily_archive(path: &Path) -> bool {
    if !path.file_name().is_some_and(|name| name.eq_ignore_ascii_case("Betclic.zip")) {
        return false;
    }
    let parts: Vec<_> = path.ancestors().skip(1).take(3)
        .filter_map(|dir| dir.file_name()?.to_str()).collect();
    matches!(parts.as_slice(), [day, month, year] if day.len() == 2 && month.len() == 2 && year.len() == 4
        && parts.iter().all(|part| part.bytes().all(|c| c.is_ascii_digit())))
}

/// Both callers hold JOB. Automatic runs only take paths that passed the watcher's quiet period.
pub(super) fn run(app: &AppHandle, settings: &DatabaseSettings, due: Option<Vec<PathBuf>>) -> Result<Value, &'static str> {
    let inputs: Vec<_> = settings.folders.iter().filter(|folder| folder.room == "Betclic")
        .map(|folder| PathBuf::from(&folder.path)).collect();
    if inputs.is_empty() || inputs.iter().any(|path| !path.is_absolute() || !path.is_dir()) {
        return Err("inputMissing");
    }
    let root = validate_settings(app, settings)?;
    let backend = app.state::<BackendState>().ready().ok_or("unavailable")?;
    let database = backend.database().path().ok_or("unavailable")?;
    let automatic = due.is_some();
    let mut paths = due.unwrap_or_else(|| inputs.iter().flat_map(|dir| list_import_files(dir, is_zip)).collect());
    paths.sort();
    paths.dedup();
    let mut report = ArchiveReport::default();
    let total = paths.len();
    for (index, path) in paths.iter().enumerate() {
        let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let _ = app.emit("betclic-archive-progress", json!({ "current": index + 1, "total": total, "file": file }));
        if daily_archive(path) || path.is_symlink() || !is_zip(path) || !inputs.iter().any(|dir| {
            path.starts_with(dir) && dir.canonicalize().and_then(|base| path.canonicalize().map(|p| p.starts_with(base))).unwrap_or(false)
        }) {
            report.issues.push((file, "protected".into()));
            continue;
        }
        let result = archive_source(backend.importer(), path, &root, &mut report, |source| {
            if backend.database().path().as_ref() != Some(&database) {
                return Err(Error::Message("Database changed during import".into()));
            }
            trash(source)
        });
        if let Err(err) = result {
            log::warn!("[betclic] keeping {}: {err}", path.display());
            report.issues.push((file, err.reason.into()));
        }
    }
    if report.imported > 0 {
        let _ = app.emit(HANDS_IMPORTED_EVENT, json!({ "imported": report.imported, "files": total }));
    }
    let result = json!({ "success": true, "report": report });
    if automatic {
        let _ = app.emit("betclic-archive-finished", &result);
    }
    Ok(result)
}

pub fn manual(app: &AppHandle) -> Value {
    let Ok(_guard) = JOB.try_lock() else { return json!({ "error": "busy" }) };
    let Some((_, settings)) = active_settings(app) else { return json!({ "error": "unavailable" }) };
    run(app, &settings, None).unwrap_or_else(|error| json!({ "error": error }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_and_automatic_jobs_are_mutually_exclusive() {
        let first = JOB.try_lock().unwrap();
        assert!(JOB.try_lock().is_err());
        drop(first);
        assert!(JOB.try_lock().is_ok());
    }

    #[test]
    fn old_settings_default_to_legacy_import_and_nested_archives_are_rejected() {
        let mut settings: DatabaseSettings = serde_json::from_str(r#"{"enabled":true,"folders":[]}"#).unwrap();
        assert!(!settings.archive_auto);
        let root = tempfile::tempdir().unwrap();
        let watched = [WatchedFolder { room: "Betclic".into(), path: root.path().display().to_string() }];
        let nested = tempfile::tempdir_in(root.path()).unwrap();
        settings.archive_folder = nested.path().display().to_string();
        assert_eq!(root_for(&settings, &watched), Err("overlap"));
        assert!(daily_archive(Path::new("folder/2026/12/20/Betclic.zip")));
        assert!(!daily_archive(Path::new("folder/Betclic.zip")));
    }
}
