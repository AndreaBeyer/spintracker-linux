use rusqlite::params;
use spintracker_core::{api::Backend, repos::{hand_deletion::{self, Filter, Room}, players}};

fn filter() -> Filter {
    Filter { room: None, buy_in_cents: None, date_from: None, date_to: None }
}

#[test]
fn filters_intersect_and_related_rows_leave_other_rooms_intact() {
    let dir = tempfile::tempdir().unwrap();
    let backend = Backend::open(dir.path(), None).unwrap();
    let conn = backend.database().conn().unwrap();
    // The filter dates are local days while the stored dates remain UTC.
    for (id, room, buy_in, day) in [
        ("remove", "Betclic.fr", 0.2, "2026-12-21 23:59:59"),
        ("different_date", "Betclic", 0.2, "2026-12-22 00:00:00"),
        ("different_room", "Winamax", 0.2, "2026-12-21 12:00:00"),
        ("different_buy_in", "Betclic", 1.0, "2026-12-21 12:00:00"),
        ("unibet", "Unibet", 1.0, "2026-12-21 12:00:00"),
    ] {
        let local = chrono::NaiveDateTime::parse_from_str(day, "%Y-%m-%d %H:%M:%S").unwrap();
        let utc = chrono::TimeZone::from_local_datetime(&chrono::Local, &local).single().unwrap().naive_utc();
        conn.execute("INSERT INTO hands(id, room, buy_in, date_time, player_count) VALUES(?1, ?2, ?3, ?4, 3)",
            params![id, room, buy_in, utc.to_string()]).unwrap();
        conn.execute("INSERT INTO player_hands(hand_id, player_name, net_profit, net_won_adjusted)
            VALUES(?1, 'Shared player', 1, 2)", [id]).unwrap();
        conn.execute("INSERT INTO custom_stat_hits(stat_id, hand_id, player_name, bits)
            VALUES(1, ?1, 'Shared player', 3)", [id]).unwrap();
        conn.execute("INSERT INTO hand_range_checks(hand_id, hand_class, status, computed_at)
            VALUES(?1, 'AA', 'match', CURRENT_TIMESTAMP)", [id]).unwrap();
    }
    conn.execute("INSERT INTO player_hands(hand_id, player_name) VALUES('remove', 'Only removed')", []).unwrap();
    conn.execute("INSERT INTO player_notes(player_name, room, note) VALUES('Only removed', 'Betclic', 'Keep')", []).unwrap();
    players::update_player_stats(&conn).unwrap();
    assert_eq!(backend.deletion_buy_ins().unwrap(), vec![20, 100]);
    assert_eq!(hand_deletion::count(&conn, &Filter { room: Some(Room::Betclic), ..filter() }).unwrap(), 3);
    assert_eq!(hand_deletion::count(&conn, &Filter { buy_in_cents: Some(20), ..filter() }).unwrap(), 3);
    assert_eq!(hand_deletion::count(&conn, &Filter { date_to: Some("2026-12-21".into()), ..filter() }).unwrap(), 4);
    let scope = Filter { room: Some(Room::Betclic), buy_in_cents: Some(20),
        date_from: Some("2026-12-21".into()), date_to: Some("2026-12-21".into()) };
    let mut stale = backend.preview_hand_deletion(scope.clone()).unwrap();
    assert_eq!(stale.hands, 1);
    stale.hands = 2;
    assert_eq!(backend.apply_hand_deletion(stale).unwrap(), None);
    let plan = backend.preview_hand_deletion(scope).unwrap();
    assert_eq!(backend.apply_hand_deletion(plan).unwrap(), Some(1));
    for (table, field, count) in [("hands", "id", 4), ("player_hands", "hand_id", 4),
        ("custom_stat_hits", "hand_id", 4), ("hand_range_checks", "hand_id", 4)] {
        assert_eq!(conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get::<_, i64>(0)).unwrap(), count);
        assert_eq!(conn.query_row(&format!("SELECT COUNT(*) FROM {table} WHERE {field} = 'remove'"), [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    }
    assert_eq!(conn.query_row("SELECT total_hands FROM players WHERE name = 'Shared player'", [], |r| r.get::<_, i64>(0)).unwrap(), 4);
    assert_eq!(conn.query_row("SELECT COUNT(*) FROM players WHERE name = 'Only removed'", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    assert_eq!(conn.query_row("SELECT COUNT(*) FROM player_notes", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
}

#[test]
fn refuses_unfiltered_invalid_and_out_of_date_plans() {
    let dir = tempfile::tempdir().unwrap();
    let backend = Backend::open(dir.path(), None).unwrap();
    let conn = backend.database().conn().unwrap();
    assert!(backend.preview_hand_deletion(filter()).is_err());
    assert!(backend.preview_hand_deletion(Filter { date_from: Some("2026-02-29".into()), ..filter() }).is_err());
    assert!(backend.preview_hand_deletion(Filter { date_from: Some("2026-12-22".into()),
        date_to: Some("2026-12-21".into()), ..filter() }).is_err());
    conn.execute("INSERT INTO hands(id, room) VALUES('fixture', 'Unibet')", []).unwrap();
    let plan = backend.preview_hand_deletion(Filter { room: Some(Room::Unibet), ..filter() }).unwrap();
    backend.database().bump_data_version();
    assert_eq!(backend.apply_hand_deletion(plan).unwrap(), None);
    assert_eq!(conn.query_row("SELECT COUNT(*) FROM hands", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
}
