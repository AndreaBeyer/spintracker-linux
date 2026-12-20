//! Hand history import: file picking, zip expansion and progress events.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use spintracker_core::api::Backend;
use spintracker_core::models::ImportProgress;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::backend::BackendState;

const PROGRESS_EVENT: &str = "import-progress";
// The counting phase fills the first 10% of the global progress bar.
const COUNTING_SHARE: f64 = 10.0;
const IMPORT_SHARE: f64 = 90.0;
/// Minimum delay between two progress events sent to the webview.
const EMIT_INTERVAL: Duration = Duration::from_millis(100);

fn collect_hand_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_hand_files(&path, out);
            continue;
        }
        // Only accept text/xml files from archives to avoid garbage.
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext == "txt" || ext == "xml" {
            out.push(path);
        }
    }
}

pub(crate) fn extract_zip(zip_path: &Path, dest: &Path) -> Result<Vec<PathBuf>, String> {
    let file = fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    // `extract` rejects entries that would escape the destination (zip slip).
    archive.extract(dest).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    collect_hand_files(dest, &mut files);
    Ok(files)
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub async fn run(app: AppHandle) -> Value {
    let picker_app = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        picker_app
            .dialog()
            .file()
            .add_filter("Hand History Files", &["txt", "xml", "zip"])
            .add_filter("All Files", &["*"])
            .blocking_pick_files()
    })
    .await
    .ok()
    .flatten();

    let Some(selected) = picked else {
        return json!({ "success": false, "message": "Import cancelled" });
    };
    let selected: Vec<PathBuf> = selected.into_iter().filter_map(|p| p.into_path().ok()).collect();

    let _guard = crate::autoimport::archive::JOB.lock().await;
    let Some(backend) = app.state::<BackendState>().ready() else {
        return json!({ "success": false, "message": "The backend is not ready yet." });
    };

    let millis = chrono::Utc::now().timestamp_millis();
    let temp_dir = std::env::temp_dir().join(format!("SpinTracker_Import_{millis}"));

    // Parsing and writing are blocking work.
    let work_dir = temp_dir.clone();
    let outcome = tauri::async_runtime::spawn_blocking(move || import_files(&app, &backend, &selected, &work_dir))
        .await
        .unwrap_or_else(|err| json!({ "success": false, "message": err.to_string() }));

    if temp_dir.exists() {
        if let Err(err) = fs::remove_dir_all(&temp_dir) {
            log::error!("Failed to clean up temp dir: {err}");
        }
    }
    outcome
}

fn import_files(app: &AppHandle, backend: &Arc<Backend>, selected: &[PathBuf], temp_dir: &Path) -> Value {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut errors: Vec<Value> = Vec::new();
    let mut archives = crate::autoimport::archive::SelectedArchives::new(app);
    for (index, path) in selected.iter().enumerate() {
        let is_zip = path.extension().map(|e| e.eq_ignore_ascii_case("zip")).unwrap_or(false);
        if !is_zip {
            files.push(path.clone());
            continue;
        }
        if archives.as_mut().is_some_and(|job| job.handle(backend.importer(), path)) {
            continue;
        }
        match extract_zip(path, &temp_dir.join(index.to_string())) {
            Ok(extracted) => files.extend(extracted),
            Err(err) => {
                log::error!("Failed to extract {}: {err}", path.display());
                errors.push(json!({ "file": file_name(path), "error": err }));
            }
        }
    }

    let job = archives.filter(|job| job.processed > 0);
    if let Some(job) = &job {
        let _ = app.emit("betclic-archive-finished", json!({ "report": job.report }));
    }
    if files.is_empty() && job.is_none() {
        return json!({ "success": false, "message": "No valid hand history files found to import.", "errors": errors });
    }

    let mut total_imported = 0;
    let mut total_duplicates = 0;
    let mut total_skipped = 0;
    let mut total_files = files.len();
    let mut archive_issues = 0;
    if let Some(job) = job {
        total_files += job.processed;
        total_imported += job.report.imported;
        total_duplicates += job.report.already_imported + job.report.source_duplicates;
        archive_issues = job.report.issues.len();
    }
    // Avoid the ordinary importer's cleanup pass for archive-only selections.
    let outcomes = if files.is_empty() {
        Vec::new()
    } else {
        match import_histories(app, backend, &files) {
            Ok(outcomes) => outcomes,
            Err(err) => {
                log::error!("[Import] failed: {err}");
                errors.push(json!({ "error": err.to_string() }));
                Vec::new()
            }
        }
    };
    for (path, outcome) in files.iter().zip(outcomes) {
        match outcome {
            Ok(summary) => {
                total_imported += summary.imported;
                total_duplicates += summary.duplicates;
                total_skipped += summary.skipped;
            }
            Err(err) => {
                log::error!("[Import] Error processing {}: {err}", path.display());
                errors.push(json!({ "file": file_name(path), "error": err.to_string() }));
            }
        }
    }

    // Statistics are read from per-hand flags written during the import; nothing else to refresh.
    json!({
        "success": true,
        "handsImported": total_imported,
        "handsDuplicates": total_duplicates,
        "handsRejected": total_skipped,
        "filesProcessed": total_files,
        "archiveIssues": archive_issues,
        "errors": errors,
    })
}

fn import_histories(
    app: &AppHandle, backend: &Backend, files: &[PathBuf],
) -> spintracker_core::Result<Vec<spintracker_core::Result<spintracker_core::services::ImportSummary>>> {
    let total_files = files.len();
    // Phase 1: count hands so the progress bar has a known total.
    let _ = app.emit(
        PROGRESS_EVENT,
        json!({
            "stage": "counting",
            "filesProcessed": 0,
            "totalFiles": total_files,
            "percent": 0,
            "handsImported": 0,
            "totalHands": Value::Null,
        }),
    );
    // Counting reads every file, so it runs on all cores. A file that cannot be counted only
    // leaves the total a little short.
    let total_hands_expected = backend.importer().count_hands_in(files);

    // Phase 2: import the files and relay their progress.
    let file_share = IMPORT_SHARE / total_files as f64;
    let cancel = AtomicBool::new(false);
    // Totals of the files already finished, and progress of the one being imported.
    let mut done_imported: u64 = 0;
    let mut done_duplicates: u64 = 0;
    let mut done_skipped: u64 = 0;
    let mut current_file = 0usize;
    let mut current = ImportProgress::default();
    let mut last_emit: Option<Instant> = None;

    backend.importer().import_files(files, &cancel, |index, progress| {
        if index != current_file {
            // The previous file is finished: fold its counts into the totals.
            if current.success {
                done_imported += current.hands_imported as u64;
                done_duplicates += current.hands_duplicates as u64;
                done_skipped += current.hands_skipped as u64;
            }
            current_file = index;
        }
        let finished = progress.success;
        current = progress;
        // Thousands of small files would flood the webview with events.
        if !finished && last_emit.is_some_and(|t| t.elapsed() < EMIT_INTERVAL) {
            return;
        }
        last_emit = Some(Instant::now());
        let handled = done_imported + done_duplicates + done_skipped
            + current.hands_duplicates as u64 + current.hands_imported as u64 + current.hands_skipped as u64;
        // Weighting by hands keeps the bar honest when files differ a lot in size; the per-file
        // share is only a fallback when the total could not be counted.
        let global = if total_hands_expected > 0 {
            (COUNTING_SHARE + IMPORT_SHARE * handled as f64 / total_hands_expected as f64).round()
        } else {
            let step = (f64::from(current.percent) * file_share / 100.0).round();
            (COUNTING_SHARE + (index as f64 * file_share).round() + step).round()
        };
        let _ = app.emit(
            PROGRESS_EVENT,
            json!({
                "stage": "importing",
                "filesProcessed": index,
                "totalFiles": total_files,
                "percent": global.min(100.0),
                "handsImported": done_imported + current.hands_imported as u64,
                "handsDuplicates": done_duplicates + current.hands_duplicates as u64,
                "handsRejected": done_skipped + current.hands_skipped as u64,
                "totalHands": if total_hands_expected > 0 { json!(total_hands_expected) } else { Value::Null },
            }),
        );
    })
}

/// The webview never supplies paths. Both selections come from native dialogs.
pub fn clean_betclic_zips(app: AppHandle, title: String, save_title: String) -> Result<Value, String> {
    use std::io::Write;

    let Some(selection) = app.dialog().file().set_title(title).add_filter("ZIP", &["zip"]).blocking_pick_files() else {
        return Ok(json!({ "cancelled": true }));
    };
    let paths = selection.into_iter()
        .map(|file| file.into_path().map_err(|err| err.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let Some(destination) = app.dialog().file().set_title(save_title)
        .set_file_name("Betclic_HandsExport.zip").add_filter("ZIP", &["zip"]).blocking_save_file() else {
        return Ok(json!({ "cancelled": true }));
    };
    let mut target = destination.into_path().map_err(|err| err.to_string())?;
    if !target.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("zip")) {
        target.as_mut_os_string().push(".zip");
    }
    let parent = target.parent().ok_or("Invalid output path")?;
    if crate::autoimport::watches_betclic_destination(&app, parent).map_err(|err| err.to_string())? {
        return Ok(json!({ "error": "watched" }));
    }
    let (bytes, report) = spintracker_core::services::betclic_zip::clean(&paths).map_err(|err| err.to_string())?;
    // Atomic exclusive creation also protects aliases, symlinks and concurrent saves.
    let mut file = match fs::File::create_new(&target) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => return Ok(json!({ "error": "exists" })),
        Err(err) => return Err(err.to_string()),
    };
    file.write_all(&bytes).and_then(|_| file.sync_all()).map_err(|err| err.to_string())?;
    Ok(json!({
        "success": true, "path": target.to_string_lossy(),
        "kept": report.kept, "removed": report.removed,
        "conflicts": report.conflicts, "invalidIds": report.invalid_ids,
    }))
}
