use rusqlite::params;
use spintracker_core::db::Database;
use spintracker_core::repos::hands_query::HandsQuery;
use spintracker_core::repos::player_queries::{players_overview, PlayersQuery};
use spintracker_core::repos::stats::{self, ChartQuery, StatsQuery};
use spintracker_core::repos::tournaments;

#[test]
fn selected_heroes_share_filters_but_not_tournament_ids_across_rooms() {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::open(dir.path().join("selection.db")).unwrap();
    let conn = db.conn().unwrap();
    let names = ["Ace,One", "Ace[Unibet_ab12]", "Ace's", "Other"];
    for (i, room) in ["Winamax", "Unibet", "Betclic", "Betclic"].iter().enumerate() {
        let id = format!("hand{i}");
        conn.execute("INSERT INTO players (name, room) VALUES (?1, ?2)", params![names[i], room]).unwrap();
        conn.execute(
            "INSERT INTO hands (id, game_id, room, date_time, buy_in, prize_pool, multiplier, position, player_count)
             VALUES (?1, '42', ?2, ?3, 1, 2, 2, 1, 2)",
            params![id, room, format!("2026-03-01 10:0{i}:00")],
        ).unwrap();
        conn.execute(
            "INSERT INTO player_hands (hand_id, player_name, position, net_profit, net_won_adjusted)
             VALUES (?1, ?2, 'BB', 100, ?3)",
            params![id, names[i], (i + 1) * 10],
        ).unwrap();
    }
    let search = PlayersQuery { search: Some("UNIBET".into()), limit: Some(1), ..Default::default() };
    assert_eq!(players_overview(&conn, &search).unwrap()[0]["name"], names[1]);
    let hero_name = Some(format!("\u{1f}{}", serde_json::json!([names[0], names[1], names[2], names[0]])));
    let q = StatsQuery { hero_name: hero_name.clone(), ..Default::default() };
    let dashboard = stats::dashboard_stats(&conn, &q).unwrap();
    assert_eq!(dashboard["total_hands"], 3);
    assert_eq!(dashboard["total_tournaments"], 3);
    assert_eq!(dashboard["tournaments_by_position"]["HU_BB"], 3);
    assert_eq!(dashboard["total_profit"], 3.0);
    assert_eq!(dashboard["avg_chips_ev"], 20.0);
    assert_eq!(stats::session_history(&conn, 5, &q).unwrap()[0]["tournaments"], 3);
    assert_eq!(stats::multiplier_stats(&conn, &q).unwrap()[0].total_count, 3);
    let chart = stats::winrate_chart(&conn, &ChartQuery { hero_name: hero_name.clone(), ..Default::default() }).unwrap();
    assert_eq!(chart.len(), 3);
    assert_eq!(chart[2]["tournament"], 3);
    assert_eq!(chart[2]["euro_profit"], 3.0);
    let history = tournaments::get_tournaments(&conn, &HandsQuery { hero_name, ..Default::default() }).unwrap();
    assert_eq!(history.total, 3);
    let filtered = StatsQuery { date_from: Some("2026-03-01 10:01:00".into()), ..q };
    assert_eq!(stats::dashboard_stats(&conn, &filtered).unwrap()["total_tournaments"], 2);
    let single = StatsQuery { hero_name: Some(names[0].into()), ..Default::default() };
    assert_eq!(stats::dashboard_stats(&conn, &single).unwrap()["total_tournaments"], 1);
}

#[test]
fn table_peaks_include_hidden_spins_and_exclude_unknown_durations() {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::open(dir.path().join("tables.db")).unwrap();
    let conn = db.conn().unwrap();
    conn.execute("INSERT INTO players (name, room) VALUES ('Hero', 'Winamax')", []).unwrap();
    for (game, minute, stake) in [("a", 0, 1), ("a", 5, 1), ("b", 1, 2), ("b", 2, 2), ("c", 6, 1)] {
        let id = format!("hand{minute}");
        conn.execute(
            "INSERT INTO hands (id, game_id, room, date_time, buy_in, prize_pool, multiplier, position, player_count)
             VALUES (?1, ?2, 'Winamax', ?3, ?4, 2, 2, 1, 2)",
            params![id, game, format!("2026-03-01 10:0{minute}:00"), stake],
        ).unwrap();
        conn.execute(
            "INSERT INTO player_hands (hand_id, player_name, position, net_profit, net_won_adjusted)
             VALUES (?1, 'Hero', 'BB', 100, 10)",
            [&id],
        ).unwrap();
    }
    let mut q = StatsQuery { hero_name: Some("Hero".into()), ..Default::default() };
    assert_eq!(stats::dashboard_stats(&conn, &q).unwrap()["total_tournaments"], 3);
    q.simultaneous_tables = Some(1);
    assert_eq!(stats::dashboard_stats(&conn, &q).unwrap()["total_tournaments"], 0);
    q.simultaneous_tables = Some(2);
    q.buy_in = Some(1.0);
    assert_eq!(stats::dashboard_stats(&conn, &q).unwrap()["total_hands"], 2);
    q.date_from = Some("2026-03-01 10:04:00".into());
    assert_eq!(stats::dashboard_stats(&conn, &q).unwrap()["total_hands"], 1);
    assert_eq!(stats::multiplier_stats(&conn, &q).unwrap()[0].total_count, 1);
    let mut history = HandsQuery {
        hero_name: q.hero_name.clone(),
        simultaneous_tables: q.simultaneous_tables,
        buy_in: q.buy_in,
        multiplier: Some(2),
        ..Default::default()
    };
    let spins = tournaments::get_tournaments(&conn, &history).unwrap();
    assert_eq!(spins.total, 1);
    assert_eq!(spins.tournaments[0].game_id, "a");
    history.date_from = q.date_from.clone();
    assert_eq!(tournaments::get_tournaments(&conn, &history).unwrap().tournaments[0].hand_count, 1);
    history.multiplier = Some(5);
    assert_eq!(tournaments::get_tournaments(&conn, &history).unwrap().total, 0);
    let chart = ChartQuery {
        hero_name: q.hero_name,
        simultaneous_tables: q.simultaneous_tables,
        date_from: q.date_from,
        ..Default::default()
    };
    assert_eq!(stats::winrate_chart(&conn, &chart).unwrap().len(), 1);
}
