//! Verified Betclic archive checkpoints, stored in the destination hand-history database.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};

use crate::Result;

pub(crate) fn days(
    conn: &Connection, source: &str, root: &str, stamp: &str,
) -> Result<Option<BTreeSet<NaiveDate>>> {
    let json: Option<String> = conn.query_row(
        "SELECT days_json FROM betclic_archive_files
         WHERE source_path = ?1 AND archive_root = ?2 AND file_stamp = ?3",
        params![source, root, stamp],
        |row| row.get(0),
    ).optional()?;
    Ok(json.map(|json| serde_json::from_str(&json)).transpose()?)
}

pub(crate) fn record(
    conn: &Connection, source: &str, root: &str, stamp: &str, days: &BTreeSet<NaiveDate>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO betclic_archive_files (source_path, archive_root, file_stamp, days_json)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(source_path, archive_root) DO UPDATE SET
          file_stamp = excluded.file_stamp, days_json = excluded.days_json",
        params![source, root, stamp, serde_json::to_string(days)?],
    )?;
    Ok(())
}
