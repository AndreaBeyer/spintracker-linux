//! Preview and remove an explicitly filtered subset of hand history.

use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Room {
    Betclic,
    Unibet,
    Winamax,
}

impl Room {
    fn key(self) -> &'static str {
        match self {
            Self::Betclic => "betclic",
            Self::Unibet => "unibet",
            Self::Winamax => "winamax",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Filter {
    pub room: Option<Room>,
    pub buy_in_cents: Option<i64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    pub filter: Filter,
    pub database_id: String,
    pub version: u64,
    pub hands: usize,
}

const MATCHES: &str = "
    (?1 IS NULL OR LOWER(TRIM(room)) IN (?1, ?1 || '.fr', ?1 || '.com'))
    AND (?2 IS NULL OR ROUND(buy_in * 100) = ?2)
    AND (?3 IS NULL OR date(date_time, 'localtime') >= ?3)
    AND (?4 IS NULL OR date(date_time, 'localtime') <= ?4)";

impl Filter {
    fn validate(&self) -> Result<()> {
        if self.room.is_none() && self.buy_in_cents.is_none() && self.date_from.is_none() && self.date_to.is_none() {
            return Err(Error::Message("Select a room, buy-in or date first".into()));
        }
        if self.buy_in_cents.is_some_and(|cents| cents < 0 || cents > 1_000_000_000) {
            return Err(Error::Message("Invalid buy-in".into()));
        }
        for date in [&self.date_from, &self.date_to].into_iter().flatten() {
            if date.len() != 10 || chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
                .map_or(true, |parsed| parsed.format("%Y-%m-%d").to_string().as_str() != date)
            {
                return Err(Error::Message("Invalid date".into()));
            }
        }
        if self.date_from.as_ref().zip(self.date_to.as_ref()).is_some_and(|(from, to)| from > to) {
            return Err(Error::Message("The start date must not be after the end date".into()));
        }
        Ok(())
    }
}

pub fn buy_ins(conn: &Connection) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT CAST(ROUND(buy_in * 100) AS INTEGER) AS cents
         FROM hands WHERE buy_in IS NOT NULL AND buy_in >= 0 AND buy_in <= 10000000 ORDER BY cents",
    )?;
    let rows = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

pub fn count(conn: &Connection, filter: &Filter) -> Result<usize> {
    filter.validate()?;
    Ok(conn.query_row(
        &format!("SELECT COUNT(*) FROM hands WHERE {MATCHES}"),
        params![filter.room.map(Room::key), filter.buy_in_cents, filter.date_from, filter.date_to],
        |row| row.get(0),
    )?)
}

pub fn delete(conn: &mut Connection, filter: &Filter, expected: usize) -> Result<Option<usize>> {
    filter.validate()?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if expected == 0 || count(&tx, filter)? != expected {
        return Ok(None);
    }
    tx.execute_batch(
        "CREATE TEMP TABLE scoped_delete_hands (id TEXT PRIMARY KEY) WITHOUT ROWID;
         CREATE TEMP TABLE scoped_delete_players (name TEXT PRIMARY KEY) WITHOUT ROWID;",
    )?;
    tx.execute(
        &format!("INSERT INTO scoped_delete_hands SELECT id FROM hands WHERE {MATCHES}"),
        params![filter.room.map(Room::key), filter.buy_in_cents, filter.date_from, filter.date_to],
    )?;
    tx.execute_batch(
        "INSERT INTO scoped_delete_players
           SELECT DISTINCT player_name FROM player_hands
           WHERE hand_id IN (SELECT id FROM scoped_delete_hands) AND player_name IS NOT NULL;
         DELETE FROM hand_player_flags WHERE hand_id IN (SELECT id FROM scoped_delete_hands);
         DELETE FROM custom_stat_hits WHERE hand_id IN (SELECT id FROM scoped_delete_hands);
         DELETE FROM hand_range_checks WHERE hand_id IN (SELECT id FROM scoped_delete_hands);
         DELETE FROM player_hands WHERE hand_id IN (SELECT id FROM scoped_delete_hands);",
    )?;
    let removed = tx.execute("DELETE FROM hands WHERE id IN (SELECT id FROM scoped_delete_hands)", [])?;
    if removed != expected {
        return Ok(None);
    }
    tx.execute_batch(
        "DELETE FROM players WHERE name IN (SELECT name FROM scoped_delete_players)
           AND NOT EXISTS (SELECT 1 FROM player_hands WHERE player_name = players.name);",
    )?;
    let affected: Vec<String> = {
        let mut stmt = tx.prepare(
            "SELECT name FROM scoped_delete_players
             WHERE EXISTS (SELECT 1 FROM player_hands WHERE player_name = scoped_delete_players.name)",
        )?;
        let rows = stmt.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
        rows
    };
    super::players::update_stats_for_players(&tx, &affected)?;
    tx.execute_batch("DROP TABLE scoped_delete_players; DROP TABLE scoped_delete_hands;")?;
    tx.commit()?;
    Ok(Some(removed))
}
