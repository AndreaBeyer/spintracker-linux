//! Automatic import: watches the hand-history folders and imports new hands as they are written.
//!
//! A single worker thread owns the watcher. File events are debounced, and a periodic sweep
//! catches whatever the watcher missed (and what changed while the app was closed). The worker is
//! paused while the active database is being swapped, then restarted on the new one.

pub mod archive;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use spintracker_core::api::Backend;
use spintracker_core::services::{is_history_file, list_import_files};
use tauri::{AppHandle, Emitter, Manager};

use crate::backend::{self, BackendState};
use crate::hud;

const CONFIG_FILE: &str = "auto_import.json";
const HANDS_IMPORTED_EVENT: &str = "hands-imported";
const STATUS_EVENT: &str = "auto-import-status";
/// A file is handled once it has been quiet this long: a room writes a hand in several bursts.
const DEBOUNCE: Duration = Duration::from_millis(800);
/// Safety net for missed file events.
const SWEEP_INTERVAL: Duration = Duration::from_secs(30);
/// How often the worker wakes up to check its timers.
const TICK: Duration = Duration::from_millis(250);

/// Rooms whose files can be watched.
const WATCHABLE_ROOMS: [&str; 3] = ["Winamax", "Unibet", "Betclic"];

/// Where Unibet writes its automatic exports, relative to the Documents folder.
const UNIBET_EXPORT_FOLDER: [&str; 4] = ["Unibet Poker", "History", "Exports", "Automatic"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedFolder {
    pub room: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct DatabaseSettings {
    #[serde(default)]
    archive_folder: String,
    #[serde(default)]
    archive_auto: bool,
    #[serde(default)]
    archive_trash_originals: bool,
    enabled: bool,
    folders: Vec<WatchedFolder>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Config {
    /// Settings per database id: each database has its own folders.
    databases: HashMap<String, DatabaseSettings>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum State {
    Starting,
    Off,
    NoFolder,
    Watching,
    Importing,
    Paused,
    Error,
}

#[derive(Debug, Clone, Serialize)]
struct Status {
    state: State,
    message: Option<String>,
}

enum Msg {
    /// A path the watcher reported.
    Changed(PathBuf),
    /// Re-read the settings of the active database and restart the watcher.
    Reload,
    /// Stop watching (the database is about to change).
    Pause,
}

/// Handle to the worker, kept in the Tauri state.
pub struct AutoImportState {
    sender: Mutex<Option<Sender<Msg>>>,
    status: Arc<Mutex<Status>>,
}

impl Default for AutoImportState {
    fn default() -> Self {
        Self { sender: Mutex::new(None), status: Arc::new(Mutex::new(Status { state: State::Starting, message: None })) }
    }
}

impl AutoImportState {
    fn send(&self, msg: Msg) {
        if let Some(sender) = self.sender.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref() {
            let _ = sender.send(msg);
        }
    }
}

/// Starts the worker. Safe to call once, at launch.
pub fn start(app: &AppHandle) {
    let state = app.state::<AutoImportState>();
    let (tx, rx) = channel();
    *state.sender.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(tx.clone());
    let status = state.status.clone();
    let app = app.clone();
    if let Err(err) = std::thread::Builder::new()
        .name("auto-import".into())
        .spawn(move || Worker::new(app, tx, rx, status).run())
    {
        log::error!("[auto-import] cannot start the worker: {err}");
        *state.status.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
            Status { state: State::Error, message: Some(err.to_string()) };
    }
}

/// Stops watching until [`reload`] is called.
pub fn pause(app: &AppHandle) {
    app.state::<AutoImportState>().send(Msg::Pause);
}

/// Applies the settings of the active database.
pub fn reload(app: &AppHandle) {
    app.state::<AutoImportState>().send(Msg::Reload);
}

fn config_path(app: &AppHandle) -> PathBuf {
    backend::data_dir(app).join(CONFIG_FILE)
}

fn load_config(app: &AppHandle) -> Config {
    match fs::read_to_string(config_path(app)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|err| {
            log::warn!("[auto-import] unreadable settings, using the defaults: {err}");
            Config::default()
        }),
        Err(_) => Config::default(),
    }
}

fn save_config(app: &AppHandle, config: &Config) -> Result<(), String> {
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(config_path(app), text).map_err(|e| e.to_string())
}

fn active_database_id(backend: &Backend) -> Option<String> {
    backend.registry().get_active().map(|d| d.id)
}

/// Settings of the active database.
fn active_settings(app: &AppHandle) -> Option<(String, DatabaseSettings)> {
    let backend = app.state::<BackendState>().ready()?;
    let id = active_database_id(&backend)?;
    let settings = load_config(app).databases.remove(&id).unwrap_or_else(first_run_settings);
    Some((id, settings))
}

/// A database that was never configured imports on its own: the folders found on this computer are
/// always watched (see [`all_folders`]), so a fresh install works without any setup.
fn first_run_settings() -> DatabaseSettings {
    DatabaseSettings { enabled: true, ..DatabaseSettings::default() }
}

/// Use the desktop user's Documents folder, not the package install location.
#[cfg(target_os = "linux")]
pub(crate) fn initialize_betclic_defaults(app: &AppHandle, backend: &Backend) {
    let result = (|| -> Result<(), String> {
        let Some(id) = active_database_id(backend) else { return Ok(()) };
        let mut config = match fs::read_to_string(config_path(app)) {
            Ok(text) => serde_json::from_str::<Config>(&text).map_err(|err| err.to_string())?,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(err) => return Err(err.to_string()),
        };
        // These are installation defaults, not a migration of previously chosen paths.
        if !config.databases.is_empty() {
            return Ok(());
        }
        let documents = app.path().document_dir().map_err(|err| err.to_string())?;
        let settings = default_betclic_paths(&documents).map_err(|err| err.to_string())?;
        archive::validate_settings(app, &settings).map_err(str::to_owned)?;
        config.databases.insert(id, settings);
        save_config(app, &config)
    })();
    if let Err(err) = result {
        log::warn!("[auto-import] Could not initialize default Betclic folders: {err}");
    }
}

#[cfg(target_os = "linux")]
fn default_betclic_paths(documents: &Path) -> std::io::Result<DatabaseSettings> {
    if !documents.is_absolute() {
        return Err(std::io::Error::other("Expected an absolute Documents path"));
    }
    let input = documents.join("Betclic");
    let archive = documents.join("Betclic archive");
    for folder in [&input, &archive] {
        match fs::symlink_metadata(folder) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(std::io::Error::other("A default Betclic path is not a real directory")),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => fs::create_dir_all(folder)?,
            Err(err) => return Err(err),
        }
    }
    Ok(DatabaseSettings {
        folders: vec![WatchedFolder { room: "Betclic".into(), path: input.to_string_lossy().into_owned() }],
        archive_folder: archive.to_string_lossy().into_owned(),
        // A fresh Linux setup archives incoming exports but leaves the originals in place.
        archive_auto: true,
        ..first_run_settings()
    })
}

/// The folders added by hand plus the ones found on this computer, each once.
fn all_folders(added: &[WatchedFolder], detected: Vec<WatchedFolder>) -> Vec<WatchedFolder> {
    let mut folders = added.to_vec();
    for folder in detected {
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

/// Only existing absolute folders of a watchable room are accepted: the paths come from the UI.
fn validate(folders: Vec<WatchedFolder>) -> Result<Vec<WatchedFolder>, String> {
    let mut accepted: Vec<WatchedFolder> = Vec::new();
    for folder in folders {
        if !WATCHABLE_ROOMS.contains(&folder.room.as_str()) {
            return Err(format!("Automatic import is not available for {}", folder.room));
        }
        let path = Path::new(&folder.path);
        if !path.is_absolute() || !path.is_dir() {
            return Err(format!("Not an existing folder: {}", folder.path));
        }
        if !accepted.contains(&folder) {
            accepted.push(folder);
        }
    }
    Ok(accepted)
}

/// Unibet's default export folder, when it exists.
fn unibet_folder(documents: &Path) -> Option<WatchedFolder> {
    let dir = UNIBET_EXPORT_FOLDER.iter().fold(documents.to_path_buf(), |path, part| path.join(part));
    dir.is_dir().then(|| WatchedFolder { room: "Unibet".into(), path: dir.to_string_lossy().into_owned() })
}

/// Where the rooms keep their history on a default install. Only folders that exist are returned.
fn detect_folders(app: &AppHandle) -> Vec<WatchedFolder> {
    let mut found = Vec::new();
    let mut roots: Vec<(PathBuf, &str)> = Vec::new();
    if let Ok(documents) = app.path().document_dir() {
        found.extend(unibet_folder(&documents));
        roots.push((documents.join("Winamax Poker").join("accounts"), "history"));
    }
    if let Ok(roaming) = app.path().config_dir() {
        roots.push((roaming.join("winamax").join("documents").join("accounts"), "History"));
    }
    for (accounts, history) in roots {
        let Ok(entries) = fs::read_dir(&accounts) else { continue };
        for account in entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            let dir = account.join(history);
            if dir.is_dir() {
                found.push(WatchedFolder { room: "Winamax".into(), path: dir.to_string_lossy().into_owned() });
            }
        }
    }
    found
}

pub fn get(app: &AppHandle) -> Value {
    let state = app.state::<AutoImportState>();
    let status = state.status.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    let settings = active_settings(app).map(|(_, settings)| settings).unwrap_or_default();
    json!({
        "success": true,
        "enabled": settings.enabled,
        "folders": settings.folders,
        "archiveFolder": settings.archive_folder,
        "archiveAuto": settings.archive_auto,
        "archiveTrashOriginals": settings.archive_trash_originals,
        "archiveTrashAvailable": cfg!(target_os = "linux"),
        "detected": detect_folders(app),
        "status": status,
    })
}

pub fn set(app: &AppHandle, enabled: bool, folders: Vec<WatchedFolder>, archive_folder: String, archive_auto: bool, archive_trash_originals: bool) -> Value {
    let Ok(_guard) = archive::JOB.try_lock() else { return json!({ "success": false, "error": "busy" }) };
    let folders = match validate(folders) {
        Ok(folders) => folders,
        Err(message) => return json!({ "success": false, "message": message }),
    };
    let Some(backend) = app.state::<BackendState>().ready() else {
        return json!({ "success": false, "message": "The backend is not ready yet." });
    };
    let Some(id) = active_database_id(&backend) else {
        return json!({ "success": false, "message": "No active database." });
    };
    let mut config = load_config(app);
    let settings = DatabaseSettings {
        enabled, folders, archive_folder, archive_auto,
        archive_trash_originals: cfg!(target_os = "linux") && archive_trash_originals,
    };
    if (settings.archive_auto || settings.archive_trash_originals) && !settings.folders.iter().any(|folder| folder.room == "Betclic") {
        return json!({ "success": false, "error": "inputMissing" });
    }
    let folder_changed = config.databases.get(&id).map(|s| s.archive_folder.as_str()).unwrap_or_default()
        != settings.archive_folder;
    if settings.archive_auto || settings.archive_trash_originals || (folder_changed && !settings.archive_folder.is_empty()) || Path::new(&settings.archive_folder).is_dir() {
        if let Err(error) = archive::validate_settings(app, &settings) {
            return json!({ "success": false, "error": error });
        }
    }
    config.databases.insert(id, settings);
    if let Err(message) = save_config(app, &config) {
        return json!({ "success": false, "message": message });
    }
    reload(app);
    json!({ "success": true })
}

/// Saving inside a watched folder would cause an unrelated database import.
pub fn watches_betclic_destination(app: &AppHandle, parent: &Path) -> std::io::Result<bool> {
    let parent = parent.canonicalize()?;
    for settings in load_config(app).databases.values().filter(|settings| settings.enabled) {
        for folder in settings.folders.iter().filter(|folder| folder.room == "Betclic") {
            let path = Path::new(&folder.path);
            if path.is_dir() && parent.starts_with(path.canonicalize()?) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn is_zip(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
}

fn accepts_file(path: &Path, folders: &[PathBuf], zip_folders: &[PathBuf]) -> bool {
    if is_zip(path) {
        zip_folders.iter().any(|folder| path.starts_with(folder))
    } else {
        is_history_file(path) && folders.iter().any(|folder| path.starts_with(folder))
    }
}

/// The history files a file-system event is about (creations and writes only).
fn changed_history_files(event: Event) -> Vec<PathBuf> {
    if !matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_)) {
        return Vec::new();
    }
    event.paths.into_iter().filter(|p| is_history_file(p) || is_zip(p)).collect()
}

fn stamp(path: &Path) -> Option<(u64, std::time::SystemTime)> {
    let metadata = path.metadata().ok()?;
    Some((metadata.len(), metadata.modified().ok()?))
}

struct Worker {
    app: AppHandle,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    status: Arc<Mutex<Status>>,
    watcher: Option<RecommendedWatcher>,
    folders: Vec<PathBuf>,
    zip_folders: Vec<PathBuf>,
    archive_auto: bool,
    attempted: HashMap<PathBuf, (u64, std::time::SystemTime)>,
    paused: bool,
    /// Settings still have to be applied (the backend was not ready yet, or a reload was asked).
    reload_due: bool,
    /// Files waiting for their writer to go quiet, with the time of the last event.
    pending: HashMap<PathBuf, Instant>,
    /// Some files may have hands imported without equity (the list is in the database, so it survives
    /// a restart): they are imported again once no table is open.
    equity_check_due: bool,
    last_sweep: Instant,
}

impl Worker {
    fn new(app: AppHandle, tx: Sender<Msg>, rx: Receiver<Msg>, status: Arc<Mutex<Status>>) -> Self {
        Self {
            app,
            tx,
            rx,
            status,
            watcher: None,
            folders: Vec::new(),
            zip_folders: Vec::new(),
            archive_auto: false,
            attempted: HashMap::new(),
            paused: false,
            reload_due: true,
            pending: HashMap::new(),
            equity_check_due: true,
            last_sweep: Instant::now(),
        }
    }

    fn run(mut self) {
        loop {
            match self.rx.recv_timeout(TICK) {
                Ok(Msg::Changed(path)) => {
                    if !self.paused && self.watcher.is_some() && accepts_file(&path, &self.folders, &self.zip_folders) {
                        self.pending.insert(path, Instant::now());
                    }
                }
                Ok(Msg::Reload) => {
                    self.paused = false;
                    self.reload_due = true;
                }
                Ok(Msg::Pause) => self.pause(),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if self.paused {
                continue;
            }
            if self.reload_due {
                self.apply_settings();
            }
            self.flush_quiet_files();
            self.complete_deferred();
            if self.watcher.is_some() && self.last_sweep.elapsed() >= SWEEP_INTERVAL {
                self.sweep();
            }
        }
    }

    fn set_status(&self, state: State, message: Option<String>) {
        let status = Status { state, message };
        *self.status.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = status.clone();
        let _ = self.app.emit(STATUS_EVENT, status);
    }

    fn pause(&mut self) {
        self.paused = true;
        self.watcher = None;
        self.pending.clear();
        self.set_status(State::Paused, None);
    }

    /// Reads the settings of the active database and (re)starts the watcher on its folders.
    fn apply_settings(&mut self) {
        // Settings come from the active database, known once the backend is ready.
        let Some((_, settings)) = active_settings(&self.app) else { return };
        self.reload_due = false;
        self.watcher = None;
        self.pending.clear();
        self.folders.clear();
        self.zip_folders.clear();
        self.archive_auto = settings.archive_auto;
        self.attempted.clear();
        for folder in all_folders(&settings.folders, detect_folders(&self.app)) {
            let path = PathBuf::from(folder.path);
            if path.is_dir() {
                if folder.room == "Betclic" {
                    self.zip_folders.push(path);
                } else {
                    self.folders.push(path);
                }
            }
        }

        if !settings.enabled {
            self.set_status(State::Off, None);
            return;
        }
        // Switched on but nothing to read: say so instead of looking switched off.
        if self.folders.is_empty() && self.zip_folders.is_empty() {
            self.set_status(State::NoFolder, None);
            return;
        }
        match self.watch_folders() {
            Ok(watcher) => {
                self.watcher = Some(watcher);
                self.set_status(State::Watching, None);
                // Catches up with what changed while the app was closed.
                self.sweep();
            }
            Err(err) => {
                log::error!("[auto-import] cannot watch the folders: {err}");
                self.set_status(State::Error, Some(err.to_string()));
            }
        }
    }

    fn watch_folders(&self) -> notify::Result<RecommendedWatcher> {
        let tx = self.tx.clone();
        let mut watcher = RecommendedWatcher::new(move |event: notify::Result<Event>| match event {
            Ok(event) => {
                for path in changed_history_files(event) {
                    let _ = tx.send(Msg::Changed(path));
                }
            }
            Err(err) => log::warn!("[auto-import] watcher error: {err}"),
        }, notify::Config::default().with_follow_symlinks(false))?;
        for folder in &self.folders {
            watcher.watch(folder, RecursiveMode::Recursive)?;
        }
        for folder in &self.zip_folders {
            if !self.folders.contains(folder) {
                watcher.watch(folder, RecursiveMode::Recursive)?;
            }
        }
        Ok(watcher)
    }

    /// Queues every history file whose size or modification time differs from the last import.
    fn sweep(&mut self) {
        self.last_sweep = Instant::now();
        let Some(backend) = self.app.state::<BackendState>().ready() else { return };
        let mut changed = Vec::new();
        let histories = self.folders.iter().flat_map(|folder| list_import_files(folder, is_history_file));
        let archives = self.zip_folders.iter().flat_map(|folder| list_import_files(folder, is_zip));
        for path in histories.chain(archives) {
            if self.archive_auto && is_zip(&path) {
                if stamp(&path).map_or(true, |value| self.attempted.get(&path) != Some(&value)) {
                    changed.push(path);
                }
                continue;
            }
            match backend.importer().needs_live_import(&path) {
                Ok(true) => changed.push(path),
                Ok(false) => {}
                Err(err) => log::warn!("[auto-import] cannot check {}: {err}", path.display()),
            }
        }
        // Old events are already pending; the sweep adds its files as if they had just changed.
        let now = Instant::now().checked_sub(DEBOUNCE).unwrap_or_else(Instant::now);
        for path in changed {
            self.pending.entry(path).or_insert(now);
        }
    }

    /// Imports again, with equity, the files that were imported while a table was open, as soon as
    /// no table is. The files come from the database, so hands left without equity before a restart
    /// are completed too.
    fn complete_deferred(&mut self) {
        if !self.equity_check_due || hud::table_mode() {
            return;
        }
        let Some(backend) = self.app.state::<BackendState>().ready() else { return };
        self.equity_check_due = false;
        let files = match backend.importer().files_missing_equity() {
            Ok(files) => files,
            Err(err) => {
                log::error!("[auto-import] cannot list the files missing equity: {err}");
                return;
            }
        };
        if files.is_empty() {
            return;
        }
        for path in files.iter().filter(|p| p.is_file()) {
            if let Err(err) = backend.importer().reimport_path(path) {
                log::error!("[auto-import] completing {}: {err}", path.display());
            }
        }
        log::info!("[auto-import] equity completed for {} files", files.len());
        let _ = self.app.emit(HANDS_IMPORTED_EVENT, json!({ "imported": 0, "files": files.len() }));
    }

    fn flush_quiet_files(&mut self) {
        let mut due: Vec<PathBuf> =
            self.pending.iter().filter(|(_, last)| last.elapsed() >= DEBOUNCE).map(|(path, _)| path.clone()).collect();
        if due.is_empty() {
            return;
        }
        let Some(backend) = self.app.state::<BackendState>().ready() else { return };
        let _guard = if due.iter().any(|p| is_zip(p)) {
            let Ok(guard) = archive::JOB.try_lock() else { return };
            Some(guard)
        } else {
            None
        };
        for path in &due {
            self.pending.remove(path);
        }

        let (mut hands, mut files) = (0usize, 0usize);
        let mut failure = None;
        // A setting can change between the event and the reload message.
        let current = due.iter().any(|path| is_zip(path)).then(|| active_settings(&self.app)).flatten();
        if self.archive_auto || current.as_ref().is_some_and(|(_, settings)| settings.archive_auto) {
            let archives: Vec<_> = due.iter().filter(|p| is_zip(p) && p.is_file()).cloned().collect();
            due.retain(|p| !is_zip(p));
            if !archives.is_empty() {
                for path in &archives {
                    if let Some(value) = stamp(path) {
                        self.attempted.insert(path.clone(), value);
                    }
                }
                if let Some((_, settings)) = current {
                    if settings.enabled && settings.archive_auto {
                        if let Err(error) = archive::run(&self.app, &settings, Some(archives)) {
                            let _ = self.app.emit("betclic-archive-finished", json!({ "error": error }));
                        }
                    }
                }
                self.attempted.retain(|path, _| path.exists());
            }
        }
        if due.is_empty() {
            return;
        }
        self.set_status(State::Importing, None);
        for path in due {
            if !path.is_file() {
                continue;
            }
            if is_zip(&path) {
                if path.is_symlink() || !accepts_file(&path, &self.folders, &self.zip_folders) {
                    continue;
                }
                match backend.importer().import_betclic_zip(&path) {
                    Ok(count) => {
                        hands += count;
                        files += usize::from(count > 0);
                    }
                    Err(err) => {
                        log::error!("[auto-import] {}: {err}", path.display());
                        failure = Some(err.to_string());
                    }
                }
                continue;
            }
            // No equity while the user sits at a table: the file is completed afterwards.
            let equity = !hud::table_mode();
            match backend.importer().import_path(&path, equity) {
                Ok(Some(result)) if result.imported > 0 => {
                    hands += result.imported;
                    files += 1;
                    if !equity {
                        self.equity_check_due = true;
                    }
                }
                Ok(_) => {}
                Err(err) => {
                    log::error!("[auto-import] {}: {err}", path.display());
                    failure = Some(err.to_string());
                }
            }
        }
        match failure {
            Some(message) => self.set_status(State::Error, Some(message)),
            None => self.set_status(State::Watching, None),
        }
        if hands > 0 {
            log::info!("[auto-import] {hands} hands imported from {files} files");
            let _ = self.app.emit(HANDS_IMPORTED_EVENT, json!({ "imported": hands, "files": files }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn default_betclic_folders_enable_archiving_but_keep_the_originals() {
        let root = tempfile::tempdir().unwrap();
        let docs = root.path().join("Localized Documents");
        let settings = default_betclic_paths(&docs).unwrap();
        let upload = docs.join("Betclic");
        let archive = docs.join("Betclic archive");
        assert!(upload.is_dir() && archive.is_dir());
        assert_eq!(settings.folders, [WatchedFolder {
            room: "Betclic".into(), path: upload.to_string_lossy().into_owned()
        }]);
        assert_eq!(Path::new(&settings.archive_folder), archive);
        assert!(settings.enabled && settings.archive_auto);
        assert!(!settings.archive_trash_originals);

        let previous = archive.join("existing.zip");
        fs::write(&previous, b"existing archive").unwrap();
        default_betclic_paths(&docs).unwrap();
        assert_eq!(fs::read(previous).unwrap(), b"existing archive");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn default_betclic_folders_do_not_follow_redirected_paths() {
        let root = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(root.path(), root.path().join("Betclic")).unwrap();
        assert!(default_betclic_paths(root.path()).is_err());
        assert!(!root.path().join("Betclic archive").exists());
    }

    #[test]
    fn only_existing_absolute_folders_of_watchable_rooms_are_accepted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_string_lossy().into_owned();
        let ok = WatchedFolder { room: "Winamax".into(), path: path.clone() };
        assert_eq!(validate(vec![ok.clone(), ok.clone()]).unwrap(), vec![ok]);

        assert!(validate(vec![WatchedFolder { room: "Betclic".into(), path: path.clone() }]).is_ok());
        assert!(validate(vec![WatchedFolder { room: "Unknown".into(), path: path.clone() }]).is_err());
        let unibet = WatchedFolder { room: "Unibet".into(), path: path.clone() };
        assert_eq!(validate(vec![unibet.clone()]).unwrap(), vec![unibet]);
        assert!(validate(vec![WatchedFolder { room: "Winamax".into(), path: "relative/dir".into() }]).is_err());
        assert!(validate(vec![WatchedFolder { room: "Winamax".into(), path: format!("{path}/missing") }]).is_err());
    }

    #[test]
    fn only_betclic_folders_accept_zip_exports() {
        let folders = [PathBuf::from("history")];
        let exports = [PathBuf::from("exports")];
        let accepts = |path: &str| accepts_file(Path::new(path), &folders, &exports);
        assert!(accepts("exports/hands.ZIP"));
        assert!(accepts("exports/account/session/hands.zip"));
        assert!(!accepts("exports-other/hands.zip"));
        assert!(!accepts("exports/hands.txt"));
        assert!(!accepts("exports/hands.zip.part"));
        assert!(!accepts("history/hands.zip"));
        assert!(accepts("history/nested/hands.txt"));
    }

    #[test]
    fn archive_scan_includes_nested_exports_only() {
        let root = tempfile::tempdir().unwrap();
        let nested = root.path().join("account/session");
        fs::create_dir_all(&nested).unwrap();
        let archive = nested.join("hands.ZIP");
        fs::write(&archive, "").unwrap();
        fs::write(nested.join("hands.txt"), "").unwrap();
        assert_eq!(list_import_files(root.path(), is_zip), vec![archive]);
    }

    #[test]
    fn the_real_watcher_reports_created_and_appended_history_files_only() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = channel();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            if let Ok(event) = event {
                for path in changed_history_files(event) {
                    let _ = tx.send(path);
                }
            }
        })
        .unwrap();
        let nested = dir.path().join("account/session");
        fs::create_dir_all(&nested).unwrap();
        watcher.watch(dir.path(), RecursiveMode::Recursive).unwrap();

        let history = dir.path().join("hands.txt");
        fs::write(dir.path().join("notes.log"), "ignored").unwrap();
        fs::write(&history, "first hand
").unwrap();
        let mut file = fs::OpenOptions::new().append(true).open(&history).unwrap();
        std::io::Write::write_all(&mut file, b"second hand
").unwrap();
        drop(file);

        let first = rx.recv_timeout(Duration::from_secs(5)).expect("an event for the history file");
        assert_eq!(first.file_name(), history.file_name());
        // Whatever follows concerns the same file: the .log file never shows up.
        while let Ok(path) = rx.recv_timeout(Duration::from_millis(500)) {
            assert_eq!(path.file_name(), history.file_name());
        }

        let partial = nested.join("export.zip.part");
        let archive = nested.join("export.ZIP");
        fs::write(&partial, "partial download").unwrap();
        fs::rename(partial, &archive).unwrap();
        let event = rx.recv_timeout(Duration::from_secs(5)).expect("an event for the completed ZIP");
        assert_eq!(event.file_name(), archive.file_name());
    }

    #[test]
    fn unibet_default_folder_is_detected_only_when_it_exists() {
        let documents = tempfile::tempdir().unwrap();
        assert_eq!(unibet_folder(documents.path()), None);

        let export = documents.path().join("Unibet Poker").join("History").join("Exports").join("Automatic");
        fs::create_dir_all(&export).unwrap();
        let found = unibet_folder(documents.path()).expect("the folder exists now");
        assert_eq!((found.room.as_str(), Path::new(&found.path)), ("Unibet", export.as_path()));
    }

    #[test]
    fn a_database_never_configured_has_the_import_on() {
        assert!(first_run_settings().enabled);
    }

    #[test]
    fn detected_folders_are_always_watched_next_to_the_added_ones_without_duplicates() {
        let folder = |path: &str| WatchedFolder { room: "Winamax".into(), path: path.into() };
        let all = all_folders(&[folder("C:\\mine"), folder("C:\\found")], vec![folder("C:\\found"), folder("C:\\other")]);
        assert_eq!(all, vec![folder("C:\\mine"), folder("C:\\found"), folder("C:\\other")]);
    }

    #[test]
    fn config_is_read_per_database() {
        let text = r#"{"databases":{"a":{"enabled":true,"folders":[{"room":"Winamax","path":"C:\\x"}]}}}"#;
        let config: Config = serde_json::from_str(text).unwrap();
        assert!(config.databases["a"].enabled);
        assert!(config.databases.get("b").is_none());
    }
}
