//! Independent post-session samples for each imported room and player.
use std::collections::BTreeMap;

use crate::engines::button_open::{Sample, MAX_BB, MIN_BB, MIN_LIMP_PERCENT, MIN_SAMPLE};
use crate::repos::player_queries::visit_button_hands;
use crate::Result;
use rusqlite::Connection;
use serde_json::{json, Value};

pub fn report(conn: &Connection, ids: &[i64]) -> Result<Value> {
    let mut accounts = BTreeMap::<i64, BTreeMap<String, Sample>>::new();
    visit_button_hands(conn, ids, |id, room, name, stacks, blinds, text| {
        let rooms = accounts.entry(id).or_default();
        rooms.entry(room.to_owned()).or_default().record(name, stacks, blinds, text);
    })?;
    let players: BTreeMap<_, _> = accounts.into_iter().map(|(id, rooms)| {
        let results: Vec<_> = rooms.into_iter().map(|(room, sample)| {
            json!({"room": room, "sample": sample, "probable": sample.probable()})
        }).collect();
        (id, results)
    }).collect();
    Ok(json!({
        "players": players,
        "rule": {"minBB": MIN_BB, "maxBB": MAX_BB, "minimum": MIN_SAMPLE, "percent": MIN_LIMP_PERCENT}
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use rusqlite::params;

    #[test]
    fn same_name_in_two_rooms_never_pools_samples_or_changes_manual_status() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("test.db")).unwrap();
        let conn = db.conn().unwrap();
        conn.execute("INSERT INTO players (id, name, is_reg, is_reg_forced) VALUES (1, 'A', 1, 1)", []).unwrap();
        for n in 0..103 {
            let room = if n < 50 { "First" } else { "Second" };
            let count = if n == 99 { 2 } else { 3 };
            let position = if n == 100 { "Unknown" } else { "BTN" };
            let stack = (n != 101).then_some(400);
            let id = n.to_string();
            conn.execute("INSERT INTO hands (id, room, player_count, blinds, preflop_action)
                          VALUES (?1, ?2, ?3, '10/20', 'A calls 20')", params![id, room, count]).unwrap();
            conn.execute("INSERT INTO player_hands (hand_id, player_name, position, stack)
                          VALUES (?1, 'A', ?2, 400), (?1, 'B', 'SB', 400), (?1, 'C', 'BB', ?3)",
                          params![id, position, stack]).unwrap();
        }
        conn.execute("DELETE FROM player_hands WHERE hand_id = '102' AND player_name = 'C'", []).unwrap();
        let data = report(&conn, &[1]).unwrap();
        let rooms = &data["players"]["1"];
        assert_eq!(rooms[0]["sample"]["opportunities"], 50);
        assert_eq!(rooms[0]["probable"], true);
        assert_eq!(rooms[1]["sample"]["opportunities"], 49);
        assert!(rooms[1]["probable"].is_null());
        assert!(conn.query_row("SELECT is_reg AND is_reg_forced FROM players WHERE id=1", [], |r| r.get::<_, bool>(0)).unwrap());
    }
}
