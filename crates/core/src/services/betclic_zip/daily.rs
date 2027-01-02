//! Strict archival path. Original exports are left untouched.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde::Serialize;

use super::{encode, hand_id, read_entries, Histories, MAX_BYTES};
use crate::repos::{betclic_archives, hands};
use crate::services::Importer;
use crate::{Error, Result};

#[derive(Debug, thiserror::Error)]
#[error("{reason}: {source}")]
pub struct ArchiveFailure {
    pub reason: &'static str,
    source: Error,
}

impl From<Error> for ArchiveFailure {
    fn from(source: Error) -> Self {
        Self { reason: "review", source }
    }
}

impl From<std::io::Error> for ArchiveFailure {
    fn from(source: std::io::Error) -> Self {
        Error::from(source).into()
    }
}

fn failure(reason: &'static str, detail: impl Into<String>) -> ArchiveFailure {
    ArchiveFailure { reason, source: Error::Message(detail.into()) }
}

type Checked<T> = std::result::Result<T, ArchiveFailure>;

#[derive(Default, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveReport {
    pub days: BTreeSet<NaiveDate>,
    pub archived: usize,
    pub renamed: usize,
    pub trashed: usize,
    pub imported: usize,
    pub duplicates: usize,
    /// Repetitions within the source also count as database duplicates after commit.
    #[serde(skip)]
    pub source_duplicates: usize,
    pub already_imported: usize,
    pub issues: Vec<(String, String)>,
}

impl ArchiveReport {
    pub fn is_actionable(&self) -> bool {
        self.archived > 0 || self.imported > 0 || self.renamed > 0 || self.trashed > 0 || !self.issues.is_empty()
    }
}

pub fn source_zip_stamp(path: &Path) -> Option<String> {
    let metadata = path.symlink_metadata().ok()?;
    if !metadata.is_file() {
        return None;
    }
    let modified = metadata.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;
    let mut stamp = format!("{}:{}", metadata.len(), modified.as_nanos());
    #[cfg(unix)]
    {
        use std::{fmt::Write, os::unix::fs::MetadataExt};
        // Detect replacements and same-size edits even when an exporter preserves mtime.
        write!(&mut stamp, ":{}:{}:{}:{}", metadata.dev(), metadata.ino(), metadata.ctime(), metadata.ctime_nsec()).ok()?;
    }
    Some(stamp)
}

/// Returns false when an unchanged source is already verified for this database and destination.
pub fn archive_source_if_needed(
    importer: &Importer, path: &Path, root: &Path, report: &mut ArchiveReport, force: bool,
) -> Checked<bool> {
    ensure_local_archive_root(root)?;
    let canonical = path.canonicalize().ok();
    let stamp = source_zip_stamp(path).map(|s| format!("local-date-v1:{s}"));
    let key = canonical.as_deref().and_then(Path::to_str).zip(root.to_str()).zip(stamp.as_deref());
    if let Some(((source, destination), stamp)) = key {
        if !force {
            let days = (|| -> Result<_> {
                let conn = importer.db.conn()?;
                betclic_archives::days(&conn, source, destination, stamp)
            })();
            match days {
                Ok(Some(days)) if !days.is_empty() && days.iter().all(|date| {
                    daily_location(root, *date).symlink_metadata().is_ok_and(|entry| entry.is_file())
                }) => return Ok(false),
                Ok(_) => {}
                Err(err) => log::warn!("[betclic] Could not read archive checkpoint: {err}"),
            }
        }
        let days = archive_source(importer, path, root, report)?;
        if source_zip_stamp(path).map(|s| format!("local-date-v1:{s}")).as_deref() == Some(stamp) {
            let saved = (|| -> Result<()> {
                let conn = importer.db.conn()?;
                betclic_archives::record(&conn, source, destination, stamp, &days)
            })();
            if let Err(err) = saved {
                log::warn!("[betclic] Could not save archive checkpoint: {err}");
            }
        }
    } else {
        archive_source(importer, path, root, report)?;
    }
    Ok(true)
}

fn snapshot(path: &Path) -> Result<Vec<u8>> {
    if !path.symlink_metadata()?.is_file() {
        return Err(Error::Message("Expected a regular ZIP".into()));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Error::Message("Archive exceeds 256 MiB".into()));
    }
    Ok(bytes)
}

fn strict_history(bytes: &[u8]) -> Checked<Histories> {
    let mut history = Histories::default();
    read_entries(Cursor::new(bytes), true, |text| {
        let headers = text.lines().filter(|l| l.trim() == "*** HEADER ***").count();
        let sites = text.lines().filter(|l| l.trim_start().starts_with("Site: Betclic")).count();
        let summaries = text.lines().filter(|l| l.trim() == "*** SUMMARY ***").count();
        if headers == 0 || sites != headers || summaries != headers {
            return Err(Error::Message("Incomplete hand headers".into()));
        }
        history.read(text)
    })?;
    if !history.invalid_ids.is_empty() {
        return Err(failure("invalidId", format!("Invalid hand IDs at {:?}", history.invalid_ids)));
    }
    if !history.conflicts.is_empty() {
        return Err(failure("conflict", format!("Conflicting hands at {:?}", history.conflicts)));
    }
    Ok(history)
}

fn play_date(text: &str) -> Checked<NaiveDate> {
    let mut dates = text.lines().skip(1).take_while(|line| !line.trim_start().starts_with("***"))
        .filter_map(|line| line.trim().strip_prefix("Date & Time:"));
    let raw = dates.next().ok_or_else(|| failure("invalidDate", "Missing play date"))?.trim();
    if dates.next().is_some() {
        return Err(failure("invalidDate", "Ambiguous play date"));
    }
    crate::calendar::local_day_from_utc(raw).ok_or_else(|| failure("invalidDate", "Invalid play date"))
}

const LOCAL_DATE_MARKER: &str = ".betclic-archive-local-date-v1";
const LOCAL_DATE_VERSION: &[u8] = b"local-date-v1\n";
const INCOMPLETE_RECLASSIFICATION: &str = ".betclic-archive-reclassification-incomplete";

/// Do not add local-day data to a legacy UTC archive. Existing archives must be reclassified
/// together with the standalone Betclic Archive utility; a new root is safe to initialize.
fn ensure_local_archive_root(root: &Path) -> Checked<()> {
    if root.join(INCOMPLETE_RECLASSIFICATION).symlink_metadata().is_ok() {
        return Err(failure("review", "Archive reclassification is incomplete"));
    }
    let marker = root.join(LOCAL_DATE_MARKER);
    fn verify_marker(path: &Path) -> Checked<()> {
        if !path.symlink_metadata()?.is_file() || fs::read(path)? != LOCAL_DATE_VERSION {
            return Err(failure("review", "Invalid local-date archive marker"));
        }
        Ok(())
    }
    if marker.symlink_metadata().is_ok() {
        return verify_marker(&marker);
    }
    // A conservative recursive check: refuse an unmarked root containing any ZIP.
    fn has_zip(dir: &Path) -> std::io::Result<bool> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            if ty.is_symlink() || (ty.is_dir() && has_zip(&entry.path())?) ||
                (ty.is_file() && entry.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    if has_zip(root)? {
        // A concurrent standalone writer may have initialized this root meanwhile.
        if marker.symlink_metadata().is_ok() {
            return verify_marker(&marker);
        }
        return Err(failure("review", "Reclassify the existing UTC archive before adding local-day histories"));
    }
    let mut temp = tempfile::NamedTempFile::new_in(root)?;
    temp.write_all(LOCAL_DATE_VERSION)?;
    temp.as_file().sync_all()?;
    match temp.persist_noclobber(&marker) {
        Ok(_) => {}
        Err(err) if err.error.kind() == std::io::ErrorKind::AlreadyExists => verify_marker(&marker)?,
        Err(err) => return Err(err.error.into()),
    }
    #[cfg(unix)]
    File::open(root)?.sync_all()?;
    Ok(())
}

fn daily_location(root: &Path, date: NaiveDate) -> PathBuf {
    root.join(date.format("%Y/%m/%d").to_string()).join(format!("{}.zip", date.format("%Y-%m-%d")))
}

fn daily_path(root: &Path, date: NaiveDate) -> Result<PathBuf> {
    let mut dir = root.to_path_buf();
    for component in date.format("%Y/%m/%d").to_string().split('/') {
        dir.push(component);
        if !dir.try_exists()? {
            fs::create_dir(&dir)?;
        }
        if !dir.symlink_metadata()?.is_dir() {
            return Err(Error::Message("Invalid archive directory".into()));
        }
    }
    Ok(daily_location(root, date))
}

/// Migrate only the verified daily output, never a ZIP from an incoming folder.
fn migrate_legacy_archive(target: &Path, date: NaiveDate) -> Checked<bool> {
    let legacy = target.with_file_name("Betclic.zip");
    if !legacy.try_exists()? {
        return Ok(false);
    }
    let bytes = snapshot(&legacy)?;
    for hand in &strict_history(&bytes)?.hands {
        if play_date(hand)? != date {
            return Err(failure("review", "Wrong day in legacy archive"));
        }
    }
    let dir = target.parent().ok_or_else(|| Error::Message("Missing archive directory".into()))?;
    if !target.try_exists()? {
        // Publish the identical bytes without ever overwriting another archive.
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(&bytes)?;
        temp.as_file().sync_all()?;
        temp.persist_noclobber(target).map_err(|err| err.error)?;
    }
    if snapshot(target)? != bytes || snapshot(&legacy)? != bytes {
        return Err(failure("review", "Different legacy and dated archives for the same day"));
    }
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    // A restart after publishing but before removing the old name is safe.
    fs::remove_file(legacy)?;
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(true)
}

fn merge_day(root: &Path, date: NaiveDate, incoming: &[&str], report: &mut ArchiveReport) -> Checked<usize> {
    let target = daily_path(root, date)?;
    if migrate_legacy_archive(&target, date)? {
        report.renamed += 1;
    }
    let previous = if target.try_exists()? { Some(snapshot(&target)?) } else { None };
    let mut merged = match &previous {
        Some(bytes) => strict_history(bytes)?,
        None => Histories::default(),
    };
    for hand in &merged.hands {
        if play_date(hand)? != date {
            return Err(failure("review", "Wrong day in existing archive"));
        }
    }
    let before = merged.hands.len();
    for hand in incoming {
        merged.add(hand)?;
    }
    if !merged.conflicts.is_empty() {
        return Err(failure("conflict", format!("Conflicting history for {date}")));
    }
    let added = merged.hands.len() - before;
    if added == 0 && merged.removed == incoming.len() {
        return Ok(0);
    }
    let dir = target.parent().ok_or_else(|| Error::Message("Missing archive directory".into()))?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(&encode(&merged.hands)?)?;
    temp.as_file().sync_all()?;
    let verified = strict_history(&snapshot(temp.path())?)?;
    if verified.hands != merged.hands || verified.removed != 0 {
        return Err(failure("review", "Daily archive verification failed"));
    }
    if let Some(original) = previous {
        if snapshot(&target)? != original {
            return Err(failure("review", "Daily archive changed during merge"));
        }
        temp.persist(&target).map_err(|err| err.error)?;
    } else {
        temp.persist_noclobber(&target).map_err(|err| err.error)?;
    }
    #[cfg(unix)]
    File::open(dir)?.sync_all()?;
    Ok(added)
}

/// Restore a verified archive to the active database without modifying any ZIP.
pub fn sync_daily_archive(importer: &Importer, path: &Path, report: &mut ArchiveReport) -> Checked<()> {
    let original = snapshot(path)?;
    let source = strict_history(&original)?;
    let dates = source.hands.iter().map(|hand| play_date(hand)).collect::<Checked<BTreeSet<_>>>()?;
    let items = importer.prepare_betclic(&source.hands)?;
    for (item, text) in items.iter().zip(&source.hands) {
        let hand = &item.hand;
        if hand.id.as_deref() != hand_id(text) || !hand.room.as_deref().is_some_and(|room| room.starts_with("Betclic"))
            || hand.players.len() < 2
        {
            return Err(failure("review", "Incomplete Betclic hand"));
        }
    }
    if snapshot(path)? != original {
        return Err(failure("review", "Archive changed during synchronization"));
    }
    let mut conn = importer.db.conn()?;
    let inserted = hands::insert_archived(&mut conn, items)
        .map_err(|source| ArchiveFailure { reason: "database", source })?;
    report.days.extend(dates);
    report.imported += inserted;
    report.already_imported += source.hands.len() - inserted + source.removed;
    if inserted > 0 {
        importer.db.bump_data_version();
    }
    Ok(())
}

/// Successful days remain valid if a later day or the database fails.
fn archive_source(
    importer: &Importer,
    path: &Path,
    root: &Path,
    report: &mut ArchiveReport,
) -> Checked<BTreeSet<NaiveDate>> {
    let original = snapshot(path)?;
    let source = strict_history(&original)?;
    let mut days = BTreeMap::<NaiveDate, Vec<&str>>::new();
    for hand in &source.hands {
        days.entry(play_date(hand)?).or_default().push(hand);
    }
    let items = importer.prepare_betclic(&source.hands)?;
    for (item, text) in items.iter().zip(&source.hands) {
        let hand = &item.hand;
        if hand.id.as_deref() != hand_id(text) || !hand.room.as_deref().is_some_and(|room| room.starts_with("Betclic"))
            || hand.players.len() < 2 || !text.lines().any(|line| line.trim() == "*** SUMMARY ***")
        {
            return Err(failure("review", "Incomplete Betclic hand"));
        }
    }
    report.duplicates += source.removed;
    for (&date, incoming) in &days {
        let added = merge_day(root, date, incoming, report)?;
        report.days.insert(date);
        report.archived += added;
        report.duplicates += incoming.len() - added;
    }
    let mut conn = importer.db.conn()?;
    let inserted = hands::insert_archived(&mut conn, items)
        .map_err(|source| ArchiveFailure { reason: "database", source })?;
    report.imported += inserted;
    report.source_duplicates += source.removed;
    report.already_imported += source.hands.len() - inserted;
    if inserted > 0 {
        importer.db.bump_data_version();
    }
    // A previous day could have been moved or changed while a later day was being processed.
    let verified = days.keys().copied().collect();
    for (date, incoming) in days {
        let saved = strict_history(&snapshot(&daily_path(root, date)?)?)?;
        for text in incoming {
            let stored = hand_id(text).and_then(|id| saved.positions.get(id)).map(|&i| &saved.hands[i]);
            if !stored.is_some_and(|hand| hand.replace("\r\n", "\n") == text.replace("\r\n", "\n")) {
                return Err(failure("review", "Archived history changed during verification"));
            }
        }
    }
    if snapshot(path)? != original {
        return Err(failure("review", "Source changed during processing"));
    }
    Ok(verified)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{db::Database, engines::analytics::AnalyticsCalculator};
    use std::sync::Arc;

    fn fixture() -> (tempfile::TempDir, Importer, Vec<String>) {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("test.db")).unwrap();
        let importer = Importer::new(Arc::new(db), Arc::new(AnalyticsCalculator::default()));
        let sample = include_str!("../../../tests/fixtures/exemple-data/Betclic/21793509_ExportHH_2026-1-3.txt");
        let hands = sample.split("------------").take(3).map(|h| h.trim().to_owned()).collect();
        (dir, importer, hands)
    }

    #[test]
    fn local_day_archive_preserves_utc_and_refuses_unmarked_legacy_root() {
        use chrono::TimeZone;
        let (dir, importer, mut hands) = fixture();
        let root = dir.path().join("archive");
        fs::create_dir(&root).unwrap();
        let local = chrono::NaiveDate::from_ymd_opt(2027, 1, 2).unwrap().and_hms_opt(0, 15, 0).unwrap();
        let utc = chrono::Local.from_local_datetime(&local).single().unwrap().naive_utc();
        hands[0] = hands[0].replace("2026-01-03 02:10:06", &utc.to_string());
        let bytes = encode(&hands[..1]).unwrap();
        let source = dir.path().join("source.zip");
        fs::write(&source, &bytes).unwrap();
        let legacy = daily_path(&root, utc.date()).unwrap();
        fs::write(&legacy, &bytes).unwrap();
        let mut report = ArchiveReport::default();
        assert!(archive_source_if_needed(&importer, &source, &root, &mut report, false).is_err());
        assert_eq!(snapshot(&legacy).unwrap(), bytes);
        assert_eq!(snapshot(&source).unwrap(), bytes);
        fs::remove_file(legacy).unwrap();
        assert!(archive_source_if_needed(&importer, &source, &root, &mut report, false).unwrap());
        assert_eq!(fs::read(root.join(LOCAL_DATE_MARKER)).unwrap(), LOCAL_DATE_VERSION);
        assert!(daily_location(&root, local.date()).exists());
        assert_eq!(snapshot(&source).unwrap(), bytes);
        let conn = importer.db.conn().unwrap();
        assert_eq!(conn.query_row("SELECT date_time FROM hands", [], |r| r.get::<_, String>(0)).unwrap(), utc.to_string());
        fs::write(root.join(INCOMPLETE_RECLASSIFICATION), "").unwrap();
        assert!(archive_source_if_needed(&importer, &source, &root, &mut report, false).is_err());
    }

    #[test]
    fn synchronization_restores_missing_hands_without_changing_archive() {
        let (dir, importer, hands) = fixture();
        let date = play_date(&hands[0]).unwrap();
        let path = daily_path(dir.path(), date).unwrap();
        let original = encode(&hands).unwrap();
        fs::write(&path, &original).unwrap();
        let seed = dir.path().join("seed.zip");
        fs::write(&seed, encode(&hands[..1]).unwrap()).unwrap();
        assert_eq!(importer.import_betclic_zip(&seed).unwrap(), 1);
        fs::remove_file(seed).unwrap();
        let mut report = ArchiveReport::default();
        sync_daily_archive(&importer, &path, &mut report).unwrap();
        assert_eq!((report.imported, report.already_imported, report.archived), (2, 1, 0));
        assert_eq!(snapshot(&path).unwrap(), original);
        let mut repeat = ArchiveReport::default();
        sync_daily_archive(&importer, &path, &mut repeat).unwrap();
        assert_eq!((repeat.imported, repeat.already_imported), (0, 3));
        assert_eq!(snapshot(&path).unwrap(), original);
        let conn = importer.db.conn().unwrap();
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM hands", [], |row| row.get::<_, usize>(0)).unwrap(), 3);
    }

    #[test]
    fn synchronization_rejects_damaged_archive_without_writing() {
        let (dir, importer, _) = fixture();
        let path = dir.path().join("broken.zip");
        fs::write(&path, b"broken ZIP").unwrap();
        let mut report = ArchiveReport::default();
        assert!(sync_daily_archive(&importer, &path, &mut report).is_err());
        assert_eq!(report.imported, 0);
        assert_eq!(snapshot(&path).unwrap(), b"broken ZIP");
    }

    #[test]
    fn split_by_play_date_merge_overlap_and_reprocess_without_touching_source() {
        let (dir, importer, mut hands) = fixture();
        let root = dir.path();
        let path = root.join("unrelated-name.zip");
        hands[2] = hands[2].replace("2026-01-03", "2026-01-02");
        let original = encode(&[hands[0].clone(), hands[0].clone(), hands[2].clone()]).unwrap();
        fs::write(&path, &original).unwrap();
        let mut first = ArchiveReport::default();
        archive_source(&importer, &path, root, &mut first).unwrap();
        assert_eq!((first.archived, first.imported, first.duplicates), (2, 2, 1));
        assert!(root.join("2026/01/02/2026-01-02.zip").exists());
        assert_eq!(snapshot(&path).unwrap(), original);
        let mut retry = ArchiveReport::default();
        archive_source(&importer, &path, root, &mut retry).unwrap();
        assert_eq!((retry.archived, retry.imported, retry.duplicates, retry.already_imported), (0, 0, 3, 2));
        assert_eq!(snapshot(&path).unwrap(), original);
        fs::write(&path, encode(&hands).unwrap()).unwrap();
        let mut next = ArchiveReport::default();
        archive_source(&importer, &path, root, &mut next).unwrap();
        assert_eq!((next.archived, next.imported, next.duplicates), (1, 1, 2));
        let daily = root.join("2026/01/03/2026-01-03.zip");
        assert_eq!(strict_history(&snapshot(&daily).unwrap()).unwrap().hands, hands[..2]);
        let old = snapshot(&daily).unwrap();
        hands[0] = hands[0].replace("Buy In:", "Buy In: 999");
        fs::write(&path, encode(&hands).unwrap()).unwrap();
        assert!(archive_source(&importer, &path, root, &mut next).is_err());
        assert_eq!(snapshot(&daily).unwrap(), old);
        assert!(path.exists());
    }

    #[test]
    fn a_verified_legacy_daily_zip_is_migrated_without_touching_the_source() {
        let (dir, importer, hands) = fixture();
        let root = dir.path();
        let date = play_date(&hands[0]).unwrap();
        let target = daily_path(root, date).unwrap();
        let legacy = target.with_file_name("Betclic.zip");
        let archive = encode(&[hands[0].clone()]).unwrap();
        fs::write(&legacy, &archive).unwrap();

        let source = root.join("export.zip");
        let original = encode(&hands[..2]).unwrap();
        fs::write(&source, &original).unwrap();
        let mut report = ArchiveReport::default();
        archive_source(&importer, &source, root, &mut report).unwrap();
        assert_eq!(target.file_name().unwrap(), "2026-01-03.zip");
        assert!(!legacy.exists());
        assert_eq!(strict_history(&snapshot(&target).unwrap()).unwrap().hands, hands[..2]);
        assert_eq!(snapshot(&source).unwrap(), original);

        fs::write(&legacy, &archive).unwrap();
        let current = snapshot(&target).unwrap();
        assert!(archive_source(&importer, &source, root, &mut report).is_err());
        assert_eq!(snapshot(&legacy).unwrap(), archive);
        assert_eq!(snapshot(&target).unwrap(), current);
    }

    #[test]
    fn unchanged_exports_are_skipped_after_reopening_the_database_unless_forced() {
        let (dir, importer, hands) = fixture();
        let root = dir.path();
        let source = root.join("source.zip");
        let archive = root.join("archive");
        fs::create_dir(&archive).unwrap();
        let original = encode(&hands[..2]).unwrap();
        fs::write(&source, &original).unwrap();
        let mut first = ArchiveReport::default();
        assert!(archive_source_if_needed(&importer, &source, &archive, &mut first, false).unwrap());
        assert!(first.is_actionable());
        assert_eq!((first.archived, first.imported), (2, 2));
        drop(importer);

        let db = Database::open(root.join("test.db")).unwrap();
        let importer = Importer::new(Arc::new(db), Arc::new(AnalyticsCalculator::default()));
        let mut report = ArchiveReport::default();
        assert!(!archive_source_if_needed(&importer, &source, &archive, &mut report, false).unwrap());
        assert!(archive_source_if_needed(&importer, &source, &archive, &mut report, true).unwrap());
        assert_eq!((report.archived, report.imported, report.already_imported), (0, 0, 2));
        assert!(!report.is_actionable());

        let day = daily_location(&archive, play_date(&hands[0]).unwrap());
        fs::remove_file(day).unwrap();
        let mut repaired = ArchiveReport::default();
        assert!(archive_source_if_needed(&importer, &source, &archive, &mut repaired, false).unwrap());
        assert_eq!((repaired.archived, repaired.imported), (2, 0));
        assert_eq!(snapshot(&source).unwrap(), original);

        let elsewhere = root.join("different destination");
        fs::create_dir(&elsewhere).unwrap();
        assert!(archive_source_if_needed(&importer, &source, &elsewhere, &mut ArchiveReport::default(), false).unwrap());

        fs::write(&source, encode(&hands).unwrap()).unwrap();
        let mut changed = ArchiveReport::default();
        assert!(archive_source_if_needed(&importer, &source, &archive, &mut changed, false).unwrap());
        assert_eq!((changed.archived, changed.imported), (1, 1));
        assert!(!archive_source_if_needed(&importer, &source, &archive, &mut ArchiveReport::default(), false).unwrap());
        let mut conn = importer.db.conn().unwrap();
        hands::delete_all(&mut conn).unwrap();
        drop(conn);
        let mut restored = ArchiveReport::default();
        assert!(archive_source_if_needed(&importer, &source, &archive, &mut restored, false).unwrap());
        assert_eq!(restored.imported, 3);
    }

    #[test]
    fn invalid_headers_partial_zip_and_damaged_day_preserve_inputs() {
        let (dir, importer, hands) = fixture();
        let root = dir.path();
        let source = root.join("export.zip");
        let mut report = ArchiveReport::default();
        for bytes in [
            b"PK".to_vec(),
            encode(&[hands[0].replace("Hand ID:", "Missing:")]).unwrap(),
            encode(&[hands[0].replace("2026-01-03", "2026-02-31")]).unwrap(),
            encode(&[hands[0].clone(), hands[0].replace("Buy In:", "Buy In: 999")]).unwrap(),
        ] {
            fs::write(&source, &bytes).unwrap();
            assert!(archive_source(&importer, &source, root, &mut report).is_err());
            assert_eq!(snapshot(&source).unwrap(), bytes);
        }
        let daily = daily_path(root, play_date(&hands[0]).unwrap()).unwrap();
        fs::write(&daily, b"damaged").unwrap();
        fs::write(&source, encode(&hands).unwrap()).unwrap();
        assert!(archive_source(&importer, &source, root, &mut report).is_err());
        assert_eq!(snapshot(&daily).unwrap(), b"damaged");
        assert_eq!(report.imported, 0);
    }

    #[test]
    fn legacy_zip_import_is_confirmed_and_conflicting_stored_hands_are_never_replaced() {
        let (dir, importer, hands) = fixture();
        let source = dir.path().join("export.zip");
        fs::write(&source, encode(&hands).unwrap()).unwrap();
        assert_eq!(importer.import_betclic_zip(&source).unwrap(), 3);
        let mut report = ArchiveReport::default();
        archive_source(&importer, &source, dir.path(), &mut report).unwrap();
        assert_eq!((report.archived, report.already_imported, report.imported), (3, 3, 0));
        let conn = importer.db.conn().unwrap();
        conn.execute("UPDATE hands SET result = 'different' WHERE id = ?1", [hand_id(&hands[0]).unwrap()]).unwrap();
        let failure = archive_source(&importer, &source, dir.path(), &mut report).unwrap_err();
        assert_eq!(failure.reason, "database");
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM hands WHERE result = 'different'", [], |r| r.get::<_, usize>(0)).unwrap(), 1);
    }

    #[test]
    fn failed_player_write_rolls_back_and_reuses_verified_day() {
        let (dir, importer, hands) = fixture();
        let source = dir.path().join("export.zip");
        fs::write(&source, encode(&hands).unwrap()).unwrap();
        let conn = importer.db.conn().unwrap();
        conn.execute_batch("CREATE TRIGGER partial BEFORE INSERT ON player_hands BEGIN SELECT RAISE(IGNORE); END;").unwrap();
        let mut report = ArchiveReport::default();
        assert!(archive_source(&importer, &source, dir.path(), &mut report).is_err());
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM hands", [], |row| row.get::<_, usize>(0)).unwrap(), 0);
        conn.execute_batch("DROP TRIGGER partial").unwrap();
        archive_source(&importer, &source, dir.path(), &mut report).unwrap();
        assert_eq!((report.archived, report.imported), (3, 3));
        assert_eq!(snapshot(&source).unwrap(), encode(&hands).unwrap());
    }
}
