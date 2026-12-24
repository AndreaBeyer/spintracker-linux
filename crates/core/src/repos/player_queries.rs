//! Reading and editing players and their aliases.

use rusqlite::types::Value as SqlValue;
use rusqlite::{params, Connection, OptionalExtension, ToSql};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::players;
use super::hands_query::hero_resolution_sql;
use super::stats::{resolve_hero, selected_game_keys, selected_table_buckets, GAME_KEYS_IN_CLAUSE};
use crate::stats::{flags::Flag, registry::flag_condition};
use crate::Result;
use super::buy_in_filter::buy_in_clause;

/// Filters of the players overview.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayersQuery {
    pub limit: Option<i64>,
    pub min_hands: Option<i64>,
    pub search: Option<String>,
    pub sort_by: Option<String>,
    /// "reg" for regulars, anything else for the others.
    pub is_reg_filter: Option<String>,
    /// These filters restrict membership only, never the aggregates displayed on each row.
    pub hero_name: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub buy_in: Option<f64>,
    pub buy_ins: Option<Vec<f64>>,
    pub simultaneous_tables: Option<usize>,
    pub simultaneous_table_counts: Option<Vec<usize>>,
}

fn player_json(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "name": r.get::<_, String>(1)?,
        "room": r.get::<_, Option<String>>(2)?,
        "total_hands": r.get::<_, i64>(3)?,
        "total_profit": r.get::<_, f64>(4)?,
        "is_reg": r.get::<_, i64>(5)? == 1,
        "is_reg_forced": r.get::<_, i64>(6)? == 1,
        "last_seen": r.get::<_, Option<String>>(7)?,
    }))
}

/// Players ordered by lifetime hand count or their latest recorded hand.
pub fn players_overview(conn: &Connection, q: &PlayersQuery) -> Result<Vec<Value>> {
    let mut clauses = Vec::new();
    let mut binds: Vec<(&str, SqlValue)> = Vec::new();
    // Search before applying the picker limit so a less active account can still be selected.
    if let Some(search) = q.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        clauses.push("instr(lower(p.name), lower(@search)) > 0".into());
        binds.push(("@search", SqlValue::Text(search.into())));
    }
    if let Some(min) = q.min_hands {
        clauses.push("p.total_hands >= @minHands".into());
        binds.push(("@minHands", min.into()));
    }
    if let Some(filter) = q.is_reg_filter.as_deref().filter(|f| !f.is_empty()) {
        clauses.push("p.is_reg = @isReg".into());
        binds.push(("@isReg", i64::from(filter == "reg").into()));
    }

    let mut hands = Vec::new();
    let hero = q.hero_name.as_deref().filter(|h| !h.trim().is_empty());
    if let Some(name) = hero {
        hands.push(format!("EXISTS (SELECT 1 FROM player_hands own WHERE own.hand_id = h.id AND own.player_name IN {})",
            hero_resolution_sql("@heroName")));
        binds.push(("@heroName", SqlValue::Text(name.into())));
    }
    if let Some(from) = q.date_from.as_deref().filter(|s| !s.is_empty()) {
        hands.push("h.date_time >= @dateFrom".into());
        binds.push(("@dateFrom", SqlValue::Text(from.into())));
    }
    if let Some(to) = q.date_to.as_deref().filter(|s| !s.is_empty()) {
        hands.push("h.date_time <= @dateTo".into());
        binds.push(("@dateTo", SqlValue::Text(to.into())));
    }
    if let Some((clause, param, value)) = buy_in_clause(q.buy_in, q.buy_ins.as_deref()) {
        hands.push(clause.into());
        binds.push((param, value));
    }
    if let Some(buckets) = selected_table_buckets(q.simultaneous_tables, q.simultaneous_table_counts.as_deref()) {
        let hero = resolve_hero(conn, hero)?;
        let games = selected_game_keys(conn, hero.as_deref(), &buckets)?;
        hands.push(GAME_KEYS_IN_CLAUSE.into());
        binds.push(("@games", SqlValue::Text(serde_json::to_string(&games)?)));
    }
    if !hands.is_empty() {
        clauses.push(format!(
            "p.name IN (SELECT member.player_name FROM hands h
             JOIN player_hands member ON member.hand_id = h.id
             WHERE h.player_count <= 3 AND {})",
            hands.join(" AND "),
        ));
    }
    let where_clause = if clauses.is_empty() { String::new() } else { format!("WHERE {}", clauses.join(" AND ")) };
    let limit = if let Some(limit) = q.limit {
        binds.push(("@limit", limit.into()));
        "LIMIT @limit"
    } else {
        ""
    };
    // Keep the date independent of the membership filters, like the lifetime hand count.
    // Sort before applying the limit so recent players outside the usual picker cap can be found.
    let order = match q.sort_by.as_deref() {
        Some("last_seen_desc") => "last_seen DESC NULLS LAST, p.total_hands DESC, p.id ASC",
        Some("last_seen_asc") => "last_seen ASC NULLS LAST, p.total_hands DESC, p.id ASC",
        _ => "p.total_hands DESC",
    };
    let mut stmt = conn.prepare(&format!(
        "SELECT p.id, p.name, p.room, p.total_hands, p.total_profit, p.is_reg, p.is_reg_forced,
                (SELECT MAX(datetime(h.date_time)) FROM player_hands ph
                 JOIN hands h ON h.id = ph.hand_id WHERE ph.player_name = p.name) AS last_seen
         FROM players p {where_clause} ORDER BY {order} {limit}",
    ))?;
    let params: Vec<(&str, &dyn ToSql)> = binds.iter().map(|(n, v)| (*n, v as &dyn ToSql)).collect();
    let rows = stmt.query_map(&params[..], player_json)?.collect::<std::result::Result<_, _>>()?;
    Ok(rows)
}

/// Per-room opening actions for the requested page, on the same hands as the automatic label.
pub fn button_actions(
    conn: &Connection,
    ids: &[i64],
    mut visit: impl FnMut(i64, &str, u64, u64, u64),
) -> Result<()> {
    let opportunity = players::button_opportunity_condition();
    let limp = flag_condition("f", Flag::Limp);
    let raise = flag_condition("f", Flag::Rfi);
    let mut stmt = conn.prepare(&format!(
        "SELECT p.id, COALESCE(h.room, ''), COUNT(*), SUM({limp}), SUM({raise})
         FROM json_each(?1) ids
         CROSS JOIN players p ON p.id = ids.value
         CROSS JOIN player_hands ph ON ph.player_name = p.name
         JOIN hands h ON h.id = ph.hand_id
         JOIN hand_player_flags f ON f.hand_id = ph.hand_id AND f.player_name = ph.player_name
         WHERE {opportunity}
         GROUP BY p.id, h.room ORDER BY p.id, h.room",
    ))?;
    let mut rows = stmt.query([serde_json::to_string(ids)?])?;
    while let Some(row) = rows.next()? {
        let room: String = row.get(1)?;
        visit(row.get(0)?, &room, row.get(2)?, row.get(3)?, row.get(4)?);
    }
    Ok(())
}

/// Players met by the hero, most frequent first.
pub fn opponents_for_hero(conn: &Connection, hero_name: &str, limit: Option<i64>) -> Result<Vec<Value>> {
    let hero = hero_resolution_sql("@heroName");
    let mut stmt = conn.prepare(&format!(
        "SELECT p.id, v.player_name AS name, (SELECT h.room FROM hands h WHERE h.id = v.hand_id LIMIT 1) AS room,
                COUNT(DISTINCT v.hand_id) AS hands_vs_hero, COALESCE(p.total_profit, 0) AS total_profit,
                COALESCE(p.is_reg, 0) AS is_reg, COALESCE(p.is_reg_forced, 0) AS is_reg_forced
         FROM player_hands v
         JOIN player_hands hhero ON hhero.hand_id = v.hand_id AND hhero.player_name IN {hero}
         LEFT JOIN players p ON p.name = v.player_name
         WHERE v.player_name NOT IN {hero}
         GROUP BY v.player_name, p.id, p.total_profit, p.is_reg, p.is_reg_forced
         ORDER BY hands_vs_hero DESC {}",
        limit.map(|l| format!("LIMIT {l}")).unwrap_or_default()
    ))?;
    let rows = stmt
        .query_map(&[("@heroName", &hero_name as &dyn ToSql)][..], |r| {
            Ok(json!({
                "id": r.get::<_, Option<i64>>(0)?.unwrap_or(0),
                "name": r.get::<_, String>(1)?,
                "room": r.get::<_, Option<String>>(2)?,
                "total_hands": r.get::<_, i64>(3)?,
                "total_profit": r.get::<_, f64>(4)?,
                "is_reg": r.get::<_, i64>(5)? == 1,
                "is_reg_forced": r.get::<_, i64>(6)? == 1,
            }))
        })?
        .collect::<std::result::Result<_, _>>()?;
    Ok(rows)
}

/// Sets a manual status or restores automatic detection with None. False when the player does not exist.
pub fn set_reg_status(conn: &Connection, player_id: i64, is_reg: Option<bool>) -> Result<bool> {
    let name = conn.query_row(
        "UPDATE players SET is_reg = COALESCE(?1, is_reg),
                            is_reg_forced = ?1 IS NOT NULL, updated_at = CURRENT_TIMESTAMP
         WHERE id = ?2 RETURNING name",
        params![is_reg, player_id],
        |row| row.get::<_, String>(0),
    ).optional()?;
    let Some(name) = name else { return Ok(false) };
    if is_reg.is_none() {
        players::refresh_reg_status(conn, Some(&[name]))?;
    } else {
        players::invalidate_range_checks(conn)?;
    }
    Ok(true)
}

/// Aliases with the players linked to them.
pub fn aliases(conn: &Connection) -> Result<Vec<Value>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, p.id, p.name, p.room FROM aliases a LEFT JOIN players p ON p.alias_id = a.id ORDER BY a.name, p.name",
    )?;
    let mut out: Vec<(i64, Value)> = Vec::new();
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let alias_id: i64 = r.get(0)?;
        if !out.iter().any(|(id, _)| *id == alias_id) {
            out.push((alias_id, json!({ "id": alias_id, "name": r.get::<_, String>(1)?, "players": [] })));
        }
        if let Some(player_id) = r.get::<_, Option<i64>>(2)? {
            let alias = &mut out.iter_mut().find(|(id, _)| *id == alias_id).expect("alias just added").1;
            alias["players"].as_array_mut().expect("players is an array").push(json!({
                "id": player_id,
                "name": r.get::<_, String>(3)?,
                "room": r.get::<_, Option<String>>(4)?,
            }));
        }
    }
    Ok(out.into_iter().map(|(_, v)| v).collect())
}

pub fn create_alias(conn: &Connection, name: &str) -> Result<i64> {
    conn.execute("INSERT INTO aliases (name) VALUES (?1)", [name])?;
    Ok(conn.last_insert_rowid())
}

/// Deletes an alias after unlinking its players.
pub fn delete_alias(conn: &mut Connection, alias_id: i64) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute("UPDATE players SET alias_id = NULL WHERE alias_id = ?1", [alias_id])?;
    tx.execute("DELETE FROM aliases WHERE id = ?1", [alias_id])?;
    tx.commit()?;
    Ok(())
}

pub fn link_player_to_alias(conn: &Connection, player_id: i64, alias_id: i64) -> Result<()> {
    conn.execute("UPDATE players SET alias_id = ?1 WHERE id = ?2", params![alias_id, player_id])?;
    Ok(())
}

pub fn unlink_player_from_alias(conn: &Connection, player_id: i64) -> Result<()> {
    conn.execute("UPDATE players SET alias_id = NULL WHERE id = ?1", [player_id])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    fn fixture() -> (tempfile::TempDir, Database) {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("a.db")).unwrap();
        let conn = db.conn().unwrap();
        for (name, hands) in [("alpha", 30), ("beta", 10), ("gamma", 20)] {
            conn.execute("INSERT INTO players (name, room, total_hands, total_profit) VALUES (?1, 'Betclic', ?2, 1.5)", params![name, hands]).unwrap();
        }
        (dir, db)
    }

    #[test]
    fn overview_is_sorted_filtered_and_limited() {
        let (_dir, db) = fixture();
        let conn = db.conn().unwrap();
        let all = players_overview(&conn, &PlayersQuery::default()).unwrap();
        assert_eq!(all.iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["alpha", "gamma", "beta"]);
        let some = players_overview(&conn, &PlayersQuery { min_hands: Some(15), limit: Some(1), ..Default::default() }).unwrap();
        assert_eq!(some.len(), 1);
        assert_eq!(some[0]["is_reg"], false);
        let regs = players_overview(&conn, &PlayersQuery { is_reg_filter: Some("reg".into()), ..Default::default() }).unwrap();
        assert!(regs.is_empty());
    }

    #[test]
    fn last_seen_uses_the_latest_recorded_hand_and_sorts_before_limiting() {
        let (_dir, db) = fixture();
        let conn = db.conn().unwrap();
        for (id, name, date) in [
            ("h1", "alpha", "2026-01-03 14:25:00"),
            ("h2", "alpha", "2026-01-01 10:00:00"),
            ("h3", "beta", "2026-01-04 08:15:00"),
            ("h4", "gamma", ""),
        ] {
            conn.execute("INSERT INTO hands (id, date_time) VALUES (?1, ?2)", params![id, date]).unwrap();
            conn.execute("INSERT INTO player_hands (hand_id, player_name) VALUES (?1, ?2)", params![id, name]).unwrap();
        }
        let all = players_overview(&conn, &PlayersQuery::default()).unwrap();
        assert_eq!(all[0]["last_seen"], "2026-01-03 14:25:00");
        assert!(all[1]["last_seen"].is_null());
        assert_eq!(all[2]["last_seen"], "2026-01-04 08:15:00");
        let by_recent = players_overview(&conn, &PlayersQuery { sort_by: Some("last_seen_desc".into()), limit: Some(1), ..Default::default() }).unwrap();
        assert_eq!(by_recent[0]["name"], "beta");
        let by_oldest = players_overview(&conn, &PlayersQuery { sort_by: Some("last_seen_asc".into()), ..Default::default() }).unwrap();
        assert_eq!(by_oldest.iter().map(|p| p["name"].as_str().unwrap()).collect::<Vec<_>>(), ["alpha", "beta", "gamma"]);
        let filtered = players_overview(&conn, &PlayersQuery { date_to: Some("2026-01-02 00:00:00".into()), ..Default::default() }).unwrap();
        assert_eq!(filtered.iter().find(|p| p["name"] == "alpha").unwrap()["last_seen"], "2026-01-03 14:25:00");
        conn.execute("DELETE FROM player_hands WHERE hand_id = 'h1'", []).unwrap();
        assert_eq!(players_overview(&conn, &PlayersQuery::default()).unwrap()[0]["last_seen"], "2026-01-01 10:00:00");
    }

    #[test]
    fn header_filters_change_membership_without_changing_lifetime_rows() {
        let (_dir, db) = fixture();
        let conn = db.conn().unwrap();
        assert!(set_reg_status(&conn, 3, Some(true)).unwrap());
        for (id, game, time, buy_in, opponent) in [
            ("a1", "overlap-a", "2026-01-01 10:00:00", 2.0, "gamma"),
            ("a2", "overlap-a", "2026-01-01 10:30:00", 2.0, "gamma"),
            ("b1", "overlap-b", "2026-01-01 10:05:00", 5.0, "gamma"),
            ("b2", "overlap-b", "2026-01-01 10:10:00", 5.0, "gamma"),
            ("c1", "solo", "2026-01-02 12:00:00", 5.0, "beta"),
            ("c2", "solo", "2026-01-02 12:15:00", 5.0, "beta"),
        ] {
            conn.execute("INSERT INTO hands (id, room, game_id, date_time, buy_in, player_count)
                          VALUES (?1, 'Betclic', ?2, ?3, ?4, 2)", params![id, game, time, buy_in]).unwrap();
            conn.execute("INSERT INTO player_hands (hand_id, player_name) VALUES (?1, 'alpha'), (?1, ?2)",
                params![id, opponent]).unwrap();
        }
        let all = players_overview(&conn, &PlayersQuery::default()).unwrap();
        let filtered = |query| players_overview(&conn, &query).unwrap();
        let first = filtered(PlayersQuery { hero_name: Some("alpha".into()), buy_in: Some(5.0), simultaneous_tables: Some(2), date_to: Some("2026-01-01 23:59:59".into()), ..Default::default() });
        assert_eq!(first, &all[..2]);
        assert_eq!(first[1]["total_hands"], 20);
        assert_eq!(first[1]["total_profit"], 1.5);
        assert_eq!(first[1]["is_reg_forced"], true);
        let second = filtered(PlayersQuery { date_from: Some("2026-01-02 12:00:00".into()), date_to: Some("2026-01-02 12:10:00".into()), buy_in: Some(5.0), ..Default::default() });
        assert_eq!(second, [all[0].clone(), all[2].clone()]);
        let empty = filtered(PlayersQuery { date_from: Some("2026-01-02 00:00:00".into()), buy_in: Some(2.0), ..Default::default() });
        assert!(empty.is_empty());
        let reg = filtered(PlayersQuery { buy_in: Some(2.0), is_reg_filter: Some("reg".into()), ..Default::default() });
        assert_eq!(reg, [all[1].clone()]);
    }

    #[test]
    fn restoring_auto_detection_replaces_both_manual_statuses() {
        let (_dir, db) = fixture();
        let conn = db.conn().unwrap();
        for (hands, expected) in [(49, false), (50, true)] {
            conn.execute("UPDATE players SET total_hands = ?1 WHERE id = 1", [hands]).unwrap();
            conn.execute("INSERT OR IGNORE INTO hands (id, player_count) VALUES ('opener', 3)", []).unwrap();
            conn.execute("INSERT OR IGNORE INTO player_hands (hand_id, player_name, position) VALUES ('opener', 'alpha', 'BTN')", []).unwrap();
            use crate::stats::flags::{Flag, FLAGS_VERSION};
            let (word, mask) = Flag::RfiOpp.location();
            assert_eq!(word, 0);
            conn.execute("INSERT OR IGNORE INTO hand_player_flags (hand_id, player_name, flags_version, flags_0)
                          VALUES ('opener', 'alpha', ?1, ?2)", params![FLAGS_VERSION, mask as i64]).unwrap();
            assert!(set_reg_status(&conn, 1, Some(!expected)).unwrap());
            assert!(set_reg_status(&conn, 1, None).unwrap());
            let players = players_overview(&conn, &PlayersQuery::default()).unwrap();
            let player = players.iter().find(|p| p["id"] == 1).unwrap();
            assert_eq!(player["is_reg"], expected);
            assert_eq!(player["is_reg_forced"], false);
        }
    }

    #[test]
    fn forcing_regular_status_and_missing_players() {
        let (_dir, db) = fixture();
        let conn = db.conn().unwrap();
        assert!(set_reg_status(&conn, 1, Some(true)).unwrap());
        assert!(!set_reg_status(&conn, 999, Some(true)).unwrap());
        let first = &players_overview(&conn, &PlayersQuery { is_reg_filter: Some("reg".into()), ..Default::default() }).unwrap()[0];
        assert_eq!((first["is_reg"].as_bool(), first["is_reg_forced"].as_bool()), (Some(true), Some(true)));
    }

    #[test]
    fn aliases_group_their_players_and_deleting_unlinks() {
        let (_dir, db) = fixture();
        let mut conn = db.conn().unwrap();
        let alias = create_alias(&conn, "me").unwrap();
        link_player_to_alias(&conn, 1, alias).unwrap();
        link_player_to_alias(&conn, 2, alias).unwrap();
        let listed = aliases(&conn).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0]["players"].as_array().unwrap().len(), 2);

        unlink_player_from_alias(&conn, 2).unwrap();
        assert_eq!(aliases(&conn).unwrap()[0]["players"].as_array().unwrap().len(), 1);
        delete_alias(&mut conn, alias).unwrap();
        assert!(aliases(&conn).unwrap().is_empty());
        let linked: i64 = conn.query_row("SELECT COUNT(*) FROM players WHERE alias_id IS NOT NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(linked, 0);
    }
}
