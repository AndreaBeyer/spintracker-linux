//! Native directory policy and progress for the daily Betclic job.
use super::{active_settings, detect_folders, is_zip, load_config, DatabaseSettings, WatchedFolder, HANDS_IMPORTED_EVENT};
use crate::backend::BackendState;
use serde_json::{json, Value};
use spintracker_core::services::{betclic_zip::{archive_source_if_needed, source_zip_stamp, ArchiveReport}, list_import_files};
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

fn daily_archive(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else { return false };
    let parts: Vec<_> = path.ancestors().skip(1).take(3)
        .filter_map(|dir| dir.file_name()?.to_str()).collect();
    matches!(parts.as_slice(), [day, month, year] if day.len() == 2 && month.len() == 2 && year.len() == 4
        && parts.iter().all(|part| part.bytes().all(|c| c.is_ascii_digit()))
        && (name.eq_ignore_ascii_case("Betclic.zip")
            || name.eq_ignore_ascii_case(&format!("{year}-{month}-{day}.zip"))))
}

/// Recheck the exact same source after verifying archives and database rows.
fn recycle_verified(
    path: &Path,
    expected: Option<&str>,
    recycle: impl FnOnce(&Path) -> bool,
) -> Result<(), &'static str> {
    if expected.is_none() || source_zip_stamp(path).as_deref() != expected {
        return Err("sourceChanged");
    }
    if !recycle(path) || path.try_exists().unwrap_or(true) {
        return Err("trashFailed");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn trash_source(path: &Path) -> bool {
    std::process::Command::new("gio").arg("trash").arg("--").arg(path)
        .status().is_ok_and(|status| status.success())
}

#[cfg(not(target_os = "linux"))]
fn trash_source(_: &Path) -> bool {
    false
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
    let automatic = due.is_some();
    let mut paths = due.unwrap_or_else(|| inputs.iter().flat_map(|dir| list_import_files(dir, is_zip)).collect());
    paths.sort();
    paths.dedup();
    let mut report = ArchiveReport::default();
    let total = paths.len();
    let mut skipped = 0;
    for (index, path) in paths.iter().enumerate() {
        let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if !automatic {
            let _ = app.emit("betclic-archive-progress", json!({ "current": index + 1, "total": total, "file": file }));
        }
        if daily_archive(path) || path.is_symlink() || !is_zip(path) || !inputs.iter().any(|dir| {
            path.starts_with(dir) && dir.canonicalize().and_then(|base| path.canonicalize().map(|p| p.starts_with(base))).unwrap_or(false)
        }) {
            report.issues.push((file, "protected".into()));
            continue;
        }
        let trash = settings.archive_trash_originals && cfg!(target_os = "linux");
        let before = trash.then(|| source_zip_stamp(path)).flatten();
        // An old checkpoint alone is never permission to move a source to the Trash.
        match archive_source_if_needed(backend.importer(), path, &root, &mut report, !automatic || trash) {
            Ok(false) => skipped += 1,
            Ok(true) if trash => match recycle_verified(path, before.as_deref(), trash_source) {
                Ok(()) => report.trashed += 1,
                Err(reason) => report.issues.push((file, reason.into())),
            },
            Ok(true) => {}
            Err(err) => {
                log::warn!("[betclic] keeping {}: {err}", path.display());
                report.issues.push((file, err.reason.into()));
            }
        }
    }
    if report.imported > 0 {
        let _ = app.emit(HANDS_IMPORTED_EVENT, json!({ "imported": report.imported, "files": total }));
    }
    if skipped > 0 {
        log::info!("[betclic] Skipped {skipped} unchanged ZIP exports");
    }
    let actionable = report.is_actionable();
    let result = json!({ "success": true, "report": report });
    if automatic && actionable {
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
    fn recycling_requires_the_same_verified_source_and_keeps_failures() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("export.zip");
        std::fs::write(&source, b"initial").unwrap();
        let old = source_zip_stamp(&source).unwrap();
        std::fs::write(&source, b"replacement changed").unwrap();
        assert_eq!(recycle_verified(&source, Some(&old), |_| panic!("must not recycle changed source")), Err("sourceChanged"));
        let current = source_zip_stamp(&source).unwrap();
        assert_eq!(recycle_verified(&source, Some(&current), |_| false), Err("trashFailed"));
        assert_eq!(std::fs::read(&source).unwrap(), b"replacement changed");
        assert_eq!(recycle_verified(&source, Some(&current), |path| {
            std::fs::rename(path, dir.path().join("simulated-trash")).is_ok()
        }), Ok(()));
        assert_eq!(std::fs::read(dir.path().join("simulated-trash")).unwrap(), b"replacement changed");
    }

    #[test]
    fn old_settings_default_to_legacy_import_and_nested_archives_are_rejected() {
        let mut settings: DatabaseSettings = serde_json::from_str(r#"{"enabled":true,"folders":[]}"#).unwrap();
        assert!(!settings.archive_auto);
        assert!(!settings.archive_trash_originals);
        let root = tempfile::tempdir().unwrap();
        let watched = [WatchedFolder { room: "Betclic".into(), path: root.path().display().to_string() }];
        let nested = tempfile::tempdir_in(root.path()).unwrap();
        settings.archive_folder = nested.path().display().to_string();
        assert_eq!(root_for(&settings, &watched), Err("overlap"));
        assert!(daily_archive(Path::new("folder/2026/12/20/Betclic.zip")));
        assert!(daily_archive(Path::new("folder/2026/12/20/2026-12-20.zip")));
        assert!(!daily_archive(Path::new("folder/2026/12/20/2026-12-21.zip")));
        assert!(!daily_archive(Path::new("folder/Betclic.zip")));
    }
}
