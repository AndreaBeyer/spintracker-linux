//! Betclic archive processing. Cleaning operates only on the selected histories.
use std::collections::{BTreeSet, HashMap};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

mod daily;
pub use daily::{archive_source_if_needed, source_zip_stamp, sync_daily_archive, ArchiveFailure, ArchiveReport};

use super::importer::{decode_history, sniff};
use crate::parsers::get_parser;
use crate::{Error, Result};

const MAX_BYTES: u64 = 256 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;

/// Read entries in memory so archive paths never reach the filesystem.
pub(super) fn visit_entries(path: &Path, visit: impl FnMut(String) -> Result<()>) -> Result<()> {
    if !scan_entries(path, visit)? {
        return Err(Error::Message("No Betclic hand history in ZIP".into()));
    }
    Ok(())
}

/// Detect exports by their content, including ZIPs renamed by the user.
pub fn contains_betclic(path: &Path) -> Result<bool> {
    scan_entries(path, |_| Ok(()))
}

fn scan_entries(path: &Path, visit: impl FnMut(String) -> Result<()>) -> Result<bool> {
    if !path.is_file() || !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("zip")) {
        return Err(Error::Message("Expected a ZIP file".into()));
    }
    let file = std::fs::File::open(path)?;
    if file.metadata()?.len() > MAX_BYTES {
        return Err(Error::Message("Betclic ZIP exceeds 256 MiB".into()));
    }
    read_entries(file, false, visit)
}

fn read_entries(reader: impl Read + std::io::Seek, strict: bool, mut visit: impl FnMut(String) -> Result<()>) -> Result<bool> {
    let zip_error = |err: zip::result::ZipError| Error::Message(format!("Invalid Betclic ZIP: {err}"));
    let mut archive = zip::ZipArchive::new(reader).map_err(zip_error)?;
    if archive.len() > MAX_ENTRIES {
        return Err(Error::Message("Too many entries in Betclic ZIP".into()));
    }
    let mut remaining = MAX_BYTES;
    let mut found = false;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(zip_error)?;
        if entry.is_dir() {
            continue;
        }
        let unsupported = || Error::Message("Unrecognized ZIP entry, keeping original".into());
        let Some(name) = entry.enclosed_name() else {
            if strict { return Err(unsupported()); }
            continue;
        };
        if !entry.is_file() || !name.extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("txt") || ext.eq_ignore_ascii_case("xml")
        }) {
            if strict { return Err(unsupported()); }
            continue;
        }
        let mut bytes = Vec::new();
        entry.take(remaining + 1).read_to_end(&mut bytes)?;
        remaining = remaining.checked_sub(bytes.len() as u64)
            .ok_or_else(|| Error::Message("Expanded Betclic ZIP exceeds 256 MiB".into()))?;
        let text = decode_history(&bytes);
        if get_parser(&sniff(&text)).is_some_and(|parser| parser.room_name() == "Betclic") {
            found = true;
            visit(text)?;
        } else if strict {
            return Err(unsupported());
        }
    }
    if strict && !found {
        return Err(Error::Message("No Betclic hand history in ZIP".into()));
    }
    Ok(found)
}

#[derive(Default, Debug)]
pub struct CleanReport {
    pub kept: usize,
    pub removed: usize,
    /// One-based positions in the output, so the user can locate each case.
    pub conflicts: Vec<usize>,
    pub invalid_ids: Vec<usize>,
}

#[derive(Default)]
struct Histories {
    hands: Vec<String>,
    positions: HashMap<String, usize>,
    conflicts: BTreeSet<usize>,
    removed: usize,
    invalid_ids: Vec<usize>,
    bytes: usize,
}

impl Histories {
    fn add(&mut self, hand: &str) -> Result<()> {
        let mut position = self.hands.len();
        if let Some(id) = hand_id(hand) {
            if let Some(&index) = self.positions.get(id) {
                self.removed += 1;
                let previous = &self.hands[index];
                let old = previous.replace("\r\n", "\n");
                let new = hand.replace("\r\n", "\n");
                if old == new {
                    return Ok(());
                }
                self.conflicts.insert(index + 1);
                // Only an exact continuation proves that no earlier action was changed.
                if !new.starts_with(&old) {
                    return Ok(());
                }
                self.bytes -= previous.len();
                position = index;
            } else {
                self.positions.insert(id.to_owned(), position);
            }
        } else {
            self.invalid_ids.push(position + 1);
        }
        self.bytes += hand.len();
        if self.bytes + (self.hands.len() + 1) * DIVIDER.len() > MAX_BYTES as usize {
            return Err(Error::Message("Cleaned history exceeds 256 MiB".into()));
        }
        if position == self.hands.len() {
            self.hands.push(hand.to_owned());
        } else {
            self.hands[position] = hand.to_owned();
        }
        Ok(())
    }

    fn read(&mut self, text: String) -> Result<()> {
        if text.contains(char::REPLACEMENT_CHARACTER) {
            return Err(Error::Message("Cannot preserve invalid text encoding".into()));
        }
        // Both HandsExport layouts have a header. Only older exports have dividers.
        let before = self.hands.len() + self.removed;
        let mut start = None;
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            let marker = line.trim();
            let header = marker == "*** HEADER ***";
            if header || marker == "------------" {
                if let Some(begin) = start.take() {
                    self.add(text[begin..offset].trim_end_matches(['\r', '\n']))?;
                }
                if header {
                    start = Some(offset);
                }
            }
            offset += line.len();
        }
        if let Some(begin) = start {
            self.add(text[begin..].trim_end_matches(['\r', '\n']))?;
        }
        if self.hands.len() + self.removed == before {
            return Err(Error::Message("No Betclic hand headers found".into()));
        }
        Ok(())
    }
}

fn hand_id(hand: &str) -> Option<&str> {
    const ID_LENGTH: usize = 26;
    let mut ids = hand.lines().skip(1)
        .take_while(|line| !line.trim_start().starts_with("***"))
        .filter_map(|line| line.trim().strip_prefix("Hand ID:").map(str::trim));
    let id = ids.next()?;
    (ids.next().is_none() && id.len() == ID_LENGTH
        && id.bytes().all(|c| b"0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(&c))).then_some(id)
}

const DIVIDER: &str = "\n\n------------\n\n";

/// Finish the archive in memory before the desktop shell creates the destination.
pub fn clean(paths: &[PathBuf]) -> Result<(Vec<u8>, CleanReport)> {
    let mut histories = Histories::default();
    for path in paths {
        visit_entries(path, |text| histories.read(text))?;
    }
    if histories.hands.is_empty() {
        return Err(Error::Message("No Betclic hands selected".into()));
    }
    let bytes = encode(&histories.hands)?;
    Ok((bytes, CleanReport {
        kept: histories.hands.len(),
        removed: histories.removed,
        conflicts: histories.conflicts.into_iter().collect(),
        invalid_ids: histories.invalid_ids,
    }))
}

fn encode(hands: &[String]) -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("Betclic_HandsExport.txt", zip::write::SimpleFileOptions::default())
        .map_err(|err| Error::Message(err.to_string()))?;
    for (index, hand) in hands.iter().enumerate() {
        if index > 0 {
            zip.write_all(DIVIDER.as_bytes())?;
        }
        zip.write_all(hand.as_bytes())?;
    }
    zip.write_all(b"\n")?;
    Ok(zip.finish().map_err(|err| Error::Message(err.to_string()))?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parsers::{BetclicParser, HandParser};

    fn archive(path: &Path, entries: &[&str]) {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (index, text) in entries.iter().enumerate() {
            zip.start_file(format!("nested/{index}.TXT"), zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    fn history(bytes: Vec<u8>) -> String {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert_eq!(archive.len(), 1);
        let mut text = String::new();
        archive.by_index(0).unwrap().read_to_string(&mut text).unwrap();
        text
    }

    #[test]
    fn overlapping_archives_preserve_distinct_hands_and_original_text() {
        let dir = tempfile::tempdir().unwrap();
        let paths = [dir.path().join("first.ZIP"), dir.path().join("second.zip")];
        let sample = include_str!("../../tests/fixtures/exemple-data/Betclic/21793509_ExportHH_2026-1-3.txt");
        let mut hands = sample.split("------------").map(str::trim);
        let first = hands.next().unwrap();
        let second = hands.next().unwrap();
        let third = hands.next().unwrap().replace('\n', "\r\n");
        let partial = first.split("*** SUMMARY ***").next().unwrap();
        let different = second.replace("Buy In:", "Buy In: 999");
        archive(&paths[0], &[&format!("{partial}\n{second}\n{second}"), second]);
        archive(&paths[1], &[&format!("{first}{DIVIDER}{second}{DIVIDER}{third}"), &different]);
        let originals = paths.each_ref().map(|p| std::fs::read(p).unwrap());
        let (bytes, report) = clean(&paths).unwrap();
        assert_eq!((report.kept, report.removed), (3, 5));
        assert_eq!(report.conflicts, [1, 2]);
        assert!(report.invalid_ids.is_empty());
        assert_eq!(originals, paths.each_ref().map(|p| std::fs::read(p).unwrap()));
        let target = dir.path().join("clean.zip");
        std::fs::write(&target, &bytes).unwrap();
        let text = history(bytes);
        assert_eq!(text, format!("{first}{DIVIDER}{second}{DIVIDER}{third}\n"));
        assert_eq!(BetclicParser.parse_file(&text).hands.len(), 3);
        let (again, report) = clean(&[target]).unwrap();
        assert_eq!(history(again), text);
        assert_eq!(report.removed, 0);
    }

    #[test]
    fn missing_and_unreadable_ids_are_never_merged() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ids.zip");
        let missing = "*** HEADER ***\nSite: Betclic.fr\nGame ID: 123";
        let broken = format!("{missing}\nHand ID: ???");
        archive(&path, &[missing, missing, &broken, &broken]);
        let (bytes, report) = clean(&[path]).unwrap();
        assert_eq!((report.kept, report.removed), (4, 0));
        assert_eq!(report.invalid_ids, [1, 2, 3, 4]);
        assert_eq!(history(bytes).matches("*** HEADER ***").count(), 4);
    }

    #[test]
    fn invalid_or_unrelated_archives_fail_instead_of_producing_partial_output() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("other.zip");
        archive(&path, &["unrelated"]);
        assert!(clean(std::slice::from_ref(&path)).is_err());
        std::fs::write(&path, b"PK").unwrap();
        assert!(clean(&[path]).is_err());
    }
}
