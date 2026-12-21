//! Aggregated player records.

use rusqlite::{named_params, Connection};

use crate::stats::flags::{Flag, FLAGS_VERSION};
use crate::stats::registry::flag_condition;
use crate::Result;

const REG_MIN_HANDS: i64 = 50;
const REG_MAX_LIMP_PERCENT: i64 = 5;

/// Recomputes every player's totals and automatic label from imported hands.
pub fn update_player_stats(conn: &Connection) -> Result<()> {
    recount(conn, "", &[])?;
    refresh_reg_status(conn, None)
}

/// Names per statement; keeps the number of bound parameters far below SQLite's limit.
const NAMES_PER_STATEMENT: usize = 500;

/// Same recount as [`update_player_stats`], limited to `names`: what the automatic import needs
/// after a few hands, instead of re-aggregating the whole database.
pub fn update_stats_for_players(conn: &Connection, names: &[String]) -> Result<()> {
    for chunk in names.chunks(NAMES_PER_STATEMENT) {
        // Only `?N` placeholders are generated: the names themselves are always bound.
        let placeholders = (0..chunk.len()).map(|i| format!("?{}", i + 1)).collect::<Vec<_>>().join(", ");
        recount(conn, &format!("AND ph.player_name IN ({placeholders})"), chunk)?;
    }
    refresh_reg_status(conn, Some(names))
}

/// `extra_filter` is a fixed fragment built from placeholders only, never from user input.
fn recount(conn: &Connection, extra_filter: &str, names: &[String]) -> Result<()> {
    let sql = format!(
        "INSERT INTO players (name, room, total_hands, total_profit, total_ev_profit, updated_at)
         SELECT
             ph.player_name,
             (SELECT h.room FROM hands h WHERE h.id = ph.hand_id LIMIT 1) AS room,
             COUNT(*) AS total_hands,
             SUM(ph.net_profit) AS total_profit,
             SUM(ph.net_won_adjusted) AS total_ev_profit,
             CURRENT_TIMESTAMP
         FROM player_hands ph
         JOIN hands h ON ph.hand_id = h.id
         WHERE h.player_count <= 3 {extra_filter}
         GROUP BY ph.player_name
         ON CONFLICT(name) DO UPDATE SET
             room = excluded.room,
             total_hands = excluded.total_hands,
             total_profit = excluded.total_profit,
             total_ev_profit = excluded.total_ev_profit,
             updated_at = excluded.updated_at"
    );
    conn.execute(&sql, rusqlite::params_from_iter(names))?;
    Ok(())
}

/// Shared by the automatic label and the displayed button actions.
pub(super) fn button_opportunity_condition() -> String {
    let first_in = flag_condition("f", Flag::RfiOpp);
    format!("h.player_count = 3 AND ph.position = 'BTN' AND f.flags_version = {FLAGS_VERSION} AND {first_in}")
}

/// Uses all first-in button opportunities in three-handed pots, regardless of stack size.
pub fn refresh_reg_status(conn: &Connection, names: Option<&[String]>) -> Result<()> {
    let scope = if names.is_some() {
        "AND p.name IN (SELECT value FROM json_each(:names))"
    } else {
        ""
    };
    let opportunity = button_opportunity_condition();
    let limp = flag_condition("f", Flag::Limp);
    let sql = format!(
        "WITH classified AS MATERIALIZED (
             SELECT p.id, CASE WHEN p.total_hands >= :min_hands THEN EXISTS (
                 SELECT 1 FROM player_hands ph
                 JOIN hands h ON h.id = ph.hand_id
                 JOIN hand_player_flags f ON f.hand_id = ph.hand_id AND f.player_name = ph.player_name
                 WHERE ph.player_name = p.name AND {opportunity}
                 GROUP BY ph.player_name
                 HAVING 100 * SUM({limp}) <= :max_limp * COUNT(*)
             ) ELSE 0 END AS is_reg
             FROM players p WHERE COALESCE(p.is_reg_forced, 0) = 0 {scope}
         )
         UPDATE players SET is_reg = classified.is_reg
         FROM classified WHERE players.id = classified.id AND players.is_reg IS NOT classified.is_reg",
    );
    let mut stmt = conn.prepare(&sql)?;
    let names = names.map(serde_json::to_string).transpose()?;
    let changed = match names.as_ref() {
        Some(names) => stmt.execute(named_params! {
            ":min_hands": REG_MIN_HANDS, ":max_limp": REG_MAX_LIMP_PERCENT,
            ":names": names,
        })?,
        None => stmt.execute(named_params! {
            ":min_hands": REG_MIN_HANDS, ":max_limp": REG_MAX_LIMP_PERCENT,
        })?,
    };
    if changed > 0 {
        invalidate_range_checks(conn)?;
    }
    Ok(())
}

pub(super) fn invalidate_range_checks(conn: &Connection) -> Result<()> {
    // These are derived rows: their next read will select the correct opponent variant.
    conn.execute("DELETE FROM hand_range_checks", [])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn add_hands(conn: &Connection, player: &str, count: usize, profit: f64, start: usize) {
        for n in start..start + count {
            let id = format!("{player}-{n}");
            conn.execute("INSERT INTO hands (id, room, player_count) VALUES (?1, 'Winamax', 3)", [&id]).unwrap();
            conn.execute(
                "INSERT INTO player_hands (hand_id, player_name, net_profit, net_won_adjusted) VALUES (?1, ?2, ?3, ?3)",
                rusqlite::params![id, player, profit],
            )
            .unwrap();
        }
    }

    fn player(conn: &Connection, name: &str) -> (i64, f64, i64, i64) {
        conn.query_row(
            "SELECT total_hands, total_profit, is_reg, is_reg_forced FROM players WHERE name = ?1",
            [name],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap()
    }

    fn mark_button_sample(conn: &Connection, name: &str, opportunities: usize, limps: usize) {
        use crate::stats::flags::Flags;
        for n in 0..opportunities {
            let id = format!("{name}-{n}");
            conn.execute("UPDATE player_hands SET position = 'BTN' WHERE hand_id = ?1", [&id]).unwrap();
            let mut flags = Flags::default();
            flags.set(Flag::RfiOpp);
            if n < limps {
                flags.set(Flag::Limp);
            }
            conn.execute(
                "INSERT OR REPLACE INTO hand_player_flags (hand_id, player_name, flags_version, flags_0)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![id, name, FLAGS_VERSION, flags.words()[0] as i64],
            ).unwrap();
        }
    }

    #[test]
    fn auto_classification_uses_total_hands_and_the_exact_button_limp_rate() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("a.db")).unwrap();
        let conn = db.conn().unwrap();
        for (name, hands) in [("under", 49), ("at", 50), ("over", 50), ("unknown", 50), ("heads-up", 50)] {
            add_hands(&conn, name, hands, 2.0, 0);
        }
        mark_button_sample(&conn, "under", 20, 0);
        mark_button_sample(&conn, "at", 20, 1);
        mark_button_sample(&conn, "over", 20, 2);
        mark_button_sample(&conn, "heads-up", 20, 0);
        conn.execute("UPDATE hands SET player_count = 2 WHERE id LIKE 'heads-up-%'", []).unwrap();
        update_player_stats(&conn).unwrap();
        assert_eq!(player(&conn, "under"), (49, 98.0, 0, 0));
        assert_eq!(player(&conn, "at"), (50, 100.0, 1, 0));
        for name in ["over", "unknown", "heads-up"] {
            assert_eq!(player(&conn, name), (50, 100.0, 0, 0));
        }
    }

    #[test]
    fn automatic_labels_are_reversible_but_manual_labels_win() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("a.db")).unwrap();
        let conn = db.conn().unwrap();
        for name in ["automatic", "forced-fish", "forced-reg"] {
            add_hands(&conn, name, 50, 1.0, 0);
            mark_button_sample(&conn, name, 20, 0);
        }
        update_player_stats(&conn).unwrap();
        conn.execute("UPDATE players SET is_reg = 0, is_reg_forced = 1 WHERE name = 'forced-fish'", []).unwrap();
        conn.execute("UPDATE players SET is_reg_forced = 1 WHERE name = 'forced-reg'", []).unwrap();
        mark_button_sample(&conn, "automatic", 20, 2);
        mark_button_sample(&conn, "forced-reg", 20, 2);
        update_stats_for_players(&conn, &["automatic".into(), "forced-fish".into(), "forced-reg".into()]).unwrap();
        assert_eq!(player(&conn, "automatic").2, 0);
        assert_eq!(player(&conn, "forced-fish"), (50, 50.0, 0, 1));
        assert_eq!(player(&conn, "forced-reg"), (50, 50.0, 1, 1));
        mark_button_sample(&conn, "automatic", 20, 1);
        update_stats_for_players(&conn, &["automatic".into()]).unwrap();
        assert_eq!(player(&conn, "automatic").2, 1);
    }

    #[test]
    fn a_partial_recount_equals_the_full_one_for_the_touched_players() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("a.db")).unwrap();
        let conn = db.conn().unwrap();
        add_hands(&conn, "a", 4, 2.0, 0);
        add_hands(&conn, "b", 3, -1.0, 0);
        update_player_stats(&conn).unwrap();

        add_hands(&conn, "a", 2, 2.0, 4);
        add_hands(&conn, "b", 2, -1.0, 3);
        update_stats_for_players(&conn, &["a".to_string()]).unwrap();
        assert_eq!(player(&conn, "a"), (6, 12.0, 0, 0));
        assert_eq!(player(&conn, "b").0, 3, "untouched players keep their previous totals");

        update_stats_for_players(&conn, &["b".to_string()]).unwrap();
        let partial = (player(&conn, "a"), player(&conn, "b"));
        update_player_stats(&conn).unwrap();
        assert_eq!(partial, (player(&conn, "a"), player(&conn, "b")));
    }

    #[test]
    fn hands_with_more_than_three_players_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("a.db")).unwrap();
        let conn = db.conn().unwrap();
        add_hands(&conn, "p", 3, 1.0, 0);
        conn.execute("UPDATE hands SET player_count = 6 WHERE id = 'p-0'", []).unwrap();
        update_player_stats(&conn).unwrap();
        assert_eq!(player(&conn, "p").0, 2);
    }
}
