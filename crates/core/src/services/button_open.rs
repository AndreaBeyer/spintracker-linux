//! Opening actions at the button, shown by room after the session.

use std::collections::BTreeMap;

use crate::repos::player_queries::button_actions;
use crate::Result;
use rusqlite::Connection;
use serde_json::{json, Value};

pub fn report(conn: &Connection, ids: &[i64]) -> Result<Value> {
    let mut accounts = BTreeMap::<i64, Vec<Value>>::new();
    button_actions(conn, ids, |id, room, opportunities, limps, raises| {
        accounts.entry(id).or_default().push(json!({
            "room": room,
            "sample": { "opportunities": opportunities, "limps": limps, "raises": raises }
        }));
    })?;
    Ok(json!({ "players": accounts }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::stats::flags::{Flag, Flags, FLAGS_VERSION};
    use rusqlite::params;

    #[test]
    fn button_actions_include_all_depths_but_exclude_heads_up_and_other_seats() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("test.db")).unwrap();
        let conn = db.conn().unwrap();
        conn.execute("INSERT INTO players (id, name, is_reg, is_reg_forced) VALUES (1, 'A', 1, 1)", []).unwrap();
        for (id, room, count, position, stack, picks) in [
            ("short", "First", 3, "BTN", 80, &[Flag::RfiOpp, Flag::Limp][..]),
            ("deep", "First", 3, "BTN", 800, &[Flag::RfiOpp, Flag::Rfi][..]),
            ("fold", "Second", 3, "BTN", 600, &[Flag::RfiOpp][..]),
            ("heads-up", "First", 2, "BTN", 400, &[Flag::RfiOpp, Flag::Limp][..]),
            ("small-blind", "First", 3, "SB", 400, &[Flag::RfiOpp, Flag::Limp][..]),
            ("not-first-in", "First", 3, "BTN", 400, &[Flag::Limp][..]),
        ] {
            conn.execute("INSERT INTO hands (id, room, player_count, blinds) VALUES (?1, ?2, ?3, '10/20')",
                params![id, room, count]).unwrap();
            conn.execute("INSERT INTO player_hands (hand_id, player_name, position, stack) VALUES (?1, 'A', ?2, ?3)",
                params![id, position, stack]).unwrap();
            let mut flags = Flags::default();
            for &flag in picks {
                flags.set(flag);
            }
            conn.execute("INSERT INTO hand_player_flags (hand_id, player_name, flags_version, flags_0)
                          VALUES (?1, 'A', ?2, ?3)", params![id, FLAGS_VERSION, flags.words()[0] as i64]).unwrap();
        }
        let data = report(&conn, &[1, 2]).unwrap();
        assert_eq!(data, json!({ "players": { "1": [
            {"room":"First", "sample":{"opportunities":2, "limps":1, "raises":1}},
            {"room":"Second", "sample":{"opportunities":1, "limps":0, "raises":0}}
        ]}}));
        assert!(conn.query_row("SELECT is_reg AND is_reg_forced FROM players WHERE id=1", [], |r| r.get::<_, bool>(0)).unwrap());
    }
}
