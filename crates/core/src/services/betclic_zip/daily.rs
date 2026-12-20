//! Strict archival path. A source may be recycled only after every check succeeds.
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

use super::{encode, hand_id, read_entries, Histories, MAX_BYTES};
use crate::repos::hands;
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
    pub imported: usize,
    pub duplicates: usize,
    pub already_imported: usize,
    pub trashed: usize,
    pub issues: Vec<(String, String)>,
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
    let raw = raw.strip_suffix("(UTC)").unwrap_or(raw).trim();
    ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%Y/%m/%d %H:%M:%S"].iter()
        .find_map(|format| NaiveDateTime::parse_from_str(raw, format).ok())
        .map(|date| date.date()).ok_or_else(|| failure("invalidDate", "Invalid play date"))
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
    Ok(dir.join("Betclic.zip"))
}

fn merge_day(root: &Path, date: NaiveDate, incoming: &[&str]) -> Checked<usize> {
    let target = daily_path(root, date)?;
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

/// Successful days remain valid if a later day, the database or the recycle bin fails.
pub fn archive_source(
    importer: &Importer,
    path: &Path,
    root: &Path,
    report: &mut ArchiveReport,
    recycle: impl FnOnce(&Path) -> Result<()>,
) -> Checked<()> {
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
        let added = merge_day(root, date, incoming)?;
        report.days.insert(date);
        report.archived += added;
        report.duplicates += incoming.len() - added;
    }
    let mut conn = importer.db.conn()?;
    let inserted = hands::insert_archived(&mut conn, items)
        .map_err(|source| ArchiveFailure { reason: "database", source })?;
    report.imported += inserted;
    report.already_imported += source.hands.len() - inserted;
    if inserted > 0 {
        importer.db.bump_data_version();
    }
    // A previous day could have been moved or changed while a later day was being processed.
    for (date, incoming) in days {
        let saved = strict_history(&snapshot(&daily_path(root, date)?)?)?;
        for text in incoming {
            let stored = hand_id(text).and_then(|id| saved.positions.get(id)).map(|&i| &saved.hands[i]);
            if !stored.is_some_and(|hand| hand.replace("\r\n", "\n") == text.replace("\r\n", "\n")) {
                return Err(failure("review", "Archived history changed before recycling"));
            }
        }
    }
    if snapshot(path)? != original {
        return Err(failure("review", "Source changed during processing"));
    }
    recycle(path).map_err(|source| ArchiveFailure { reason: "trashFailed", source })?;
    report.trashed += 1;
    Ok(())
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

    fn keep(_: &Path) -> Result<()> {
        panic!("source must not be sent to trash")
    }

    #[test]
    fn split_by_play_date_merge_overlap_and_retry_after_failed_trash() {
        let (dir, importer, mut hands) = fixture();
        let root = dir.path();
        let path = root.join("unrelated-name.zip");
        hands[2] = hands[2].replace("2026-01-03", "2026-01-02");
        fs::write(&path, encode(&[hands[0].clone(), hands[0].clone(), hands[2].clone()]).unwrap()).unwrap();
        let mut first = ArchiveReport::default();
        assert!(archive_source(&importer, &path, root, &mut first, |_| Err(Error::Message("trash unavailable".into()))).is_err());
        assert_eq!((first.archived, first.imported, first.duplicates, first.trashed), (2, 2, 1, 0));
        assert!(path.exists() && root.join("2026/01/02/Betclic.zip").exists());
        let mut retry = ArchiveReport::default();
        archive_source(&importer, &path, root, &mut retry, |p| Ok(fs::rename(p, root.join("fake-trash"))?)).unwrap();
        assert_eq!((retry.archived, retry.imported, retry.duplicates, retry.already_imported, retry.trashed), (0, 0, 3, 2, 1));
        fs::write(&path, encode(&hands).unwrap()).unwrap();
        let mut next = ArchiveReport::default();
        archive_source(&importer, &path, root, &mut next, |_| Ok(())).unwrap();
        assert_eq!((next.archived, next.imported, next.duplicates), (1, 1, 2));
        let daily = root.join("2026/01/03/Betclic.zip");
        assert_eq!(strict_history(&snapshot(&daily).unwrap()).unwrap().hands, hands[..2]);
        let old = snapshot(&daily).unwrap();
        hands[0] = hands[0].replace("Buy In:", "Buy In: 999");
        fs::write(&path, encode(&hands).unwrap()).unwrap();
        assert!(archive_source(&importer, &path, root, &mut next, keep).is_err());
        assert_eq!(snapshot(&daily).unwrap(), old);
        assert!(path.exists());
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
            assert!(archive_source(&importer, &source, root, &mut report, keep).is_err());
            assert_eq!(snapshot(&source).unwrap(), bytes);
        }
        let daily = daily_path(root, play_date(&hands[0]).unwrap()).unwrap();
        fs::write(&daily, b"damaged").unwrap();
        fs::write(&source, encode(&hands).unwrap()).unwrap();
        assert!(archive_source(&importer, &source, root, &mut report, keep).is_err());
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
        archive_source(&importer, &source, dir.path(), &mut report, |_| Ok(())).unwrap();
        assert_eq!((report.archived, report.already_imported, report.imported), (3, 3, 0));
        let conn = importer.db.conn().unwrap();
        conn.execute("UPDATE hands SET result = 'different' WHERE id = ?1", [hand_id(&hands[0]).unwrap()]).unwrap();
        let failure = archive_source(&importer, &source, dir.path(), &mut report, keep).unwrap_err();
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
        assert!(archive_source(&importer, &source, dir.path(), &mut report, keep).is_err());
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM hands", [], |row| row.get::<_, usize>(0)).unwrap(), 0);
        conn.execute_batch("DROP TRIGGER partial").unwrap();
        archive_source(&importer, &source, dir.path(), &mut report, |_| Ok(())).unwrap();
        assert_eq!((report.archived, report.imported, report.trashed), (3, 3, 1));
    }
}
