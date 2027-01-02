//! The request interface end to end: import the Betclic samples, then call the routes the UI
//! calls and compare with the responses of the former HTTP API.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::OnceLock;

use serde_json::{json, Value};
use spintracker_core::api::Backend;
use spintracker_core::stats::flags::{Flag, Flags};

fn golden(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/betclic").join(name);
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn backend() -> &'static Backend {
    static BACKEND: OnceLock<(tempfile::TempDir, Backend)> = OnceLock::new();
    &BACKEND
        .get_or_init(|| {
            let dir = tempfile::tempdir().unwrap();
            let backend = Backend::open(dir.path(), None).unwrap();
            for name in ["21793509_ExportHH_2026-1-2.txt", "21793509_ExportHH_2026-1-3.txt"] {
                let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exemple-data/Betclic").join(name);
                backend.importer().import_file(&file, &AtomicBool::new(false), |_| {}).unwrap();
            }
            (dir, backend)
        })
        .1
}

/// Numbers compared as floats; `sessions_this_month` depends on today's date.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-6,
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w))),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(v, w)| same(v, w)),
        (Value::String(x), Value::String(y)) if x != y => {
            // A JSON document stored as text (structured actions).
            match (serde_json::from_str::<Value>(x), serde_json::from_str::<Value>(y)) {
                (Ok(p @ Value::Object(_)), Ok(q)) => same(&p, &q),
                _ => false,
            }
        }
        _ => a == b,
    }
}

// Keep legacy parity for the response shape and totals, but assert the new label from the hands.
fn assert_player_response(b: &Backend, response: &Value, mut expected: Value) {
    let conn = b.database().conn().unwrap();
    let mut hands = conn.prepare(
        "SELECT h.player_count, ph.position, f.flags_0, f.flags_1, f.flags_2, f.flags_3
         FROM player_hands ph JOIN hands h ON h.id = ph.hand_id
         LEFT JOIN hand_player_flags f ON f.hand_id = ph.hand_id AND f.player_name = ph.player_name
         WHERE ph.player_name = ?1 AND h.player_count <= 3",
    ).unwrap();
    for player in expected["data"].as_array_mut().unwrap() {
        let name = player["name"].as_str().unwrap();
        let mut rows = hands.query([name]).unwrap();
        let (mut total, mut opportunities, mut limps) = (0, 0, 0);
        while let Some(row) = rows.next().unwrap() {
            total += 1;
            if row.get::<_, i64>(0).unwrap() == 3 && row.get::<_, Option<String>>(1).unwrap().as_deref() == Some("BTN") {
                let flags = Flags::from_words(std::array::from_fn(|i| row.get::<_, Option<i64>>(i + 2).unwrap().unwrap_or_default() as u64));
                if flags.has(Flag::RfiOpp) {
                    opportunities += 1;
                    limps += usize::from(flags.has(Flag::Limp));
                }
            }
        }
        player["is_reg"] = json!(total >= 50 && opportunities > 0 && limps * 100 <= opportunities * 5);
    }
    assert!(same(response, &expected), "player response did not match: {response}");
}

#[test]
fn get_routes_read_their_query_string() {
    let b = backend();
    let hands = b.handle("GET", "/db/hands?limit=3", None);
    assert!(same(&hands.body, &golden("hands_default.json")));

    let mut dashboard = b.handle("GET", "/db/dashboard-stats?heroName=jmenfouu", None).body;
    let mut expected = golden("dashboard_hero.json");
    let buy_ins = dashboard["data"].as_object_mut().unwrap().remove("total_buy_ins").unwrap();
    assert!(buy_ins.as_f64().is_some_and(|cost| cost > 0.0));
    let residuals = dashboard["data"].as_object_mut().unwrap().remove("chip_residuals").unwrap();
    assert_eq!(residuals.as_array().unwrap().len() as u64, dashboard["data"]["total_tournaments"]);
    let groups = dashboard["data"].as_object_mut().unwrap().remove("theoretical_groups").unwrap();
    assert!(groups.as_array().is_some_and(|groups| !groups.is_empty()));
    let averages = dashboard["data"].as_object_mut().unwrap().remove("averages").unwrap();
    for key in ["spins_per_day", "profit_per_day", "ev_profit_per_day", "spins_per_hour", "profit_per_hour", "ev_profit_per_hour"] {
        assert!(averages[key].is_number(), "missing dashboard average: {key}");
    }
    for v in [&mut dashboard, &mut expected] {
        v["data"].as_object_mut().unwrap().remove("sessions_this_month");
        // Added after the former backend: they have no counterpart in the golden files.
        for added in ["unpriced_tournaments", "total_ev_profit", "luck_profit", "main_room"] {
            v["data"].as_object_mut().unwrap().remove(added);
        }
    }
    assert!(same(&dashboard, &expected));

    assert!(same(&b.handle("GET", "/db/buyins", None).body, &golden("buyins.json")));
    assert!(same(&b.handle("GET", "/db/session-history?limit=50", None).body, &golden("sessions_default.json")));
    assert_player_response(b, &b.handle("GET", "/db/opponents?heroName=jmenfouu&limit=5", None).body, golden("opponents.json"));
    assert!(same(&b.handle("GET", "/db/tournaments?limit=5", None).body, &golden("tournaments_default.json")));
    assert!(same(
        &b.handle("GET", "/analysis/replayer/01KE0SWZ3MWW23307PVSF796TN?heroName=jmenfouu", None).body,
        &golden("replayer.json")
    ));
}

#[test]
fn post_routes_read_their_body() {
    let b = backend();
    let hands = b.handle("POST", "/db/hands", Some(json!({"limit":4,"page":2,"position":"HU SB","result":"won","sortBy":"profit_desc","heroName":"jmenfouu","dateFrom":"2026-01-03"})));
    assert!(same(&hands.body, &golden("hands_filtered.json")));
    let tournaments = b.handle("POST", "/db/tournaments", Some(json!({"limit":5,"sortBy":"profit_desc","result":"won"})));
    assert!(same(&tournaments.body, &golden("tournaments_sorted.json")));
    let session = b.handle("POST", "/db/session-history", Some(json!({"limit":1,"heroName":"jmenfouu"})));
    assert!(same(&session.body, &golden("sessions_limit1.json")));
    let against = b.handle("POST", "/db/hands-against/bitos9233", Some(json!({"heroName":"jmenfouu","limit":3})));
    assert!(same(&against.body, &golden("hands_against.json")));
    let equity = b.handle("POST", "/equity", Some(json!({"heroCards":"Ah Kh","villainCards":"Qs Qd","board":"2h 7h 9c Js"})));
    assert!(same(&equity.body, &golden("equity.json")));
    let batch = b.handle("POST", "/equity/batch", Some(json!({"hands":[{"id":"a","heroCards":"Ah Ad","villainCards":"Kc Kd","board":"2c 7d 9h"},{"id":"b","heroCards":"Zz Ad","villainCards":"Kc Kd"}]})));
    assert!(same(&batch.body, &golden("equity_batch.json")));
}

#[test]
fn the_players_routes_and_the_detailed_stats_answer() {
    let b = backend();
    assert_player_response(b, &b.handle("GET", "/db/players?limit=5", None).body, golden("players.json"));
    let detailed = b.handle("GET", "/db/detailed-stats", None);
    assert_eq!(detailed.status, 200);
    assert_eq!(detailed.body["data"]["meta"]["players"], 503);
    assert_eq!(b.handle("POST", "/db/players/sync", Some(json!({}))).body["success"], true);
}

#[test]
fn export_summary_counts_the_hands_the_list_returns() {
    let b = backend();
    let listed = b.handle("GET", "/db/hands?limit=100000", None).body["data"]["total"].as_i64().unwrap();
    let summary = b.handle("GET", "/db/export-summary", None).body;
    let buckets = summary["data"].as_array().unwrap();
    assert!(!buckets.is_empty());
    assert_eq!(buckets.iter().map(|x| x["hands"].as_i64().unwrap()).sum::<i64>(), listed);
    assert!(buckets.iter().all(|x| x["day"].as_str().is_some_and(|d| d.len() == 10) && x["bytes"].as_i64().unwrap() > 0));
}

#[test]
fn export_days_and_today_bounds_agree_across_local_midnight() {
    use chrono::{Local, NaiveDate, TimeZone};
    let dir = tempfile::tempdir().unwrap();
    let b = Backend::open(dir.path(), None).unwrap();
    let conn = b.database().conn().unwrap();
    let date = NaiveDate::from_ymd_opt(2027, 1, 2).unwrap();
    let midnight = Local.from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap()).single().unwrap().naive_utc();
    let times = [midnight - chrono::Duration::seconds(1), midnight + chrono::Duration::minutes(13)];
    for (index, time) in times.iter().enumerate() {
        let id = format!("demo-{index}");
        conn.execute("INSERT INTO hands(id, game_id, room, date_time, buy_in, player_count, result)
            VALUES (?1, ?1, 'Betclic.fr', ?2, 1, 2, 'synthetic history')",
            rusqlite::params![id, time.to_string()]).unwrap();
        conn.execute("INSERT INTO player_hands(hand_id, player_name, cards) VALUES (?1, 'Demo Hero', 'As Ks')", [id]).unwrap();
    }
    drop(conn);
    let summary = b.handle("GET", "/db/export-summary", None).body;
    let buckets = summary["data"].as_array().unwrap();
    assert_eq!(buckets.len(), 2);
    assert_eq!(buckets[0]["day"], "2027-01-01");
    assert_eq!(buckets[1]["day"], "2027-01-02");
    let hands = b.handle("POST", "/db/hands", Some(json!({"dateFrom": midnight.to_string(), "limit": 10}))).body;
    assert_eq!(hands["data"]["total"], 1);
    assert_eq!(hands["data"]["hands"][0]["date_time"], times[1].to_string());
}


#[test]
fn multiple_buy_ins_filter_every_global_view_without_duplicate_hands() {
    let dir = tempfile::tempdir().unwrap();
    let b = Backend::open(dir.path(), None).unwrap();
    let conn = b.database().conn().unwrap();
    conn.execute("INSERT INTO players (name, room, total_hands) VALUES ('Demo Hero', 'Betclic', 3)", []).unwrap();
    for (index, stake, opponent) in [(0, 0.2, "Cheap"), (1, 1.0, "Excluded"), (2, 5.0, "High")] {
        let id = format!("hand{index}");
        conn.execute("INSERT INTO players (name, room, total_hands) VALUES (?1, 'Betclic', 10)", [opponent]).unwrap();
        conn.execute("INSERT INTO hands (id, game_id, room, date_time, buy_in, prize_pool, multiplier, position, player_count, blinds)
            VALUES (?1, ?1, 'Betclic', ?2, ?3, ?4, 2, 1, 2, '10/20')",
            rusqlite::params![id, format!("2026-03-01 10:0{index}:00"), stake, 2.0 * stake]).unwrap();
        for (name, position) in [("Demo Hero", "BB"), (opponent, "SB")] {
            conn.execute("INSERT INTO player_hands (hand_id, player_name, position, stack, net_profit, net_won_adjusted)
                VALUES (?1, ?2, ?3, 500, 100, 40)", rusqlite::params![id, name, position]).unwrap();
            conn.execute("INSERT INTO hand_player_flags (hand_id, player_name, flags_version, flags_0, flags_1)
                VALUES (?1, ?2, 1, 0, 0)", rusqlite::params![id, name]).unwrap();
        }
    }
    drop(conn);
    let params = json!({"heroName":"Demo Hero", "buyIns":[5.0, 0.2, 5.0]});
    let get = |path: &str| {
        let res = b.handle("GET", path, None);
        assert_eq!(res.status, 200, "{path}: {}", res.body);
        res.body["data"].clone()
    };
    let post = |path: &str| {
        let res = b.handle("POST", path, Some(params.clone()));
        assert_eq!(res.status, 200, "{path}: {}", res.body);
        res.body["data"].clone()
    };
    let stats = get("/db/dashboard-stats?heroName=Demo%20Hero&buyIns=5%2C0.2%2C5");
    assert_eq!(stats["total_tournaments"], 2);
    assert_eq!(stats["total_hands"], 2);
    assert!((stats["total_buy_ins"].as_f64().unwrap() - 5.2).abs() < 1e-6);
    assert_eq!(get("/db/dashboard-stats?heroName=Demo%20Hero&buyIn=1")["total_tournaments"], 1);
    assert_eq!(get("/db/dashboard-stats?heroName=Demo%20Hero")["total_tournaments"], 3);
    assert_eq!(get("/db/dashboard-stats?heroName=Demo%20Hero&buyIns=bad")["total_tournaments"], 0);
    assert_eq!(post("/db/session-history")[0]["tournaments"], 2);
    assert_eq!(post("/db/winrate-chart").as_array().unwrap().len(), 2);
    assert_eq!(post("/db/multiplier-stats")[0]["totalCount"], 2);
    assert_eq!(post("/db/tournaments")["total"], 2);
    assert_eq!(post("/db/hands")["total"], 2);
    let players = post("/db/players");
    let names: Vec<_> = players.as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"Cheap") && names.contains(&"High") && !names.contains(&"Excluded"));
    assert_eq!(players.as_array().unwrap().iter().find(|p| p["name"] == "Cheap").unwrap()["total_hands"], 10);
    let detailed = get("/db/detailed-stats?buyIns=0.2%2C5");
    assert_eq!(detailed["meta"]["player_hands"], 4);
}


#[test]
fn multiple_table_buckets_combine_before_other_filters_and_exclude_unknown_durations() {
    let dir = tempfile::tempdir().unwrap();
    let b = Backend::open(dir.path(), None).unwrap();
    let conn = b.database().conn().unwrap();
    conn.execute("INSERT INTO players (name, room) VALUES ('Demo Hero', 'Betclic')", []).unwrap();
    for (game, start, end, stake) in [
        ("peak2a", 0, 5, 1.0), ("peak2b", 1, 3, 1.0), ("solo", 6, 8, 0.2),
        ("peak3a", 10, 20, 5.0), ("peak3b", 11, 19, 1.0), ("peak3c", 12, 18, 5.0),
        ("unknown", 30, 30, 0.2),
    ] {
        conn.execute("INSERT INTO players (name, room, total_hands) VALUES (?1, 'Betclic', 10)", [game]).unwrap();
        let minutes = if start == end { vec![start] } else { vec![start, end] };
        for minute in minutes {
            let hand = format!("{game}-{minute}");
            conn.execute("INSERT INTO hands (id, game_id, room, date_time, buy_in, prize_pool, multiplier, position, player_count)
                VALUES (?1, ?2, 'Betclic', ?3, ?4, ?5, 2, 1, 2)",
                rusqlite::params![hand, game, format!("2026-03-01 10:{minute:02}:00"), stake, 2.0 * stake]).unwrap();
            for (name, position) in [("Demo Hero", "BB"), (game, "SB")] {
                conn.execute("INSERT INTO player_hands (hand_id, player_name, position, stack, net_profit, net_won_adjusted)
                    VALUES (?1, ?2, ?3, 500, 100, 40)", rusqlite::params![hand, name, position]).unwrap();
            }
        }
    }
    drop(conn);
    let get = |path: &str| {
        let res = b.handle("GET", path, None);
        assert_eq!(res.status, 200, "{path}: {}", res.body);
        res.body["data"].clone()
    };
    let stats = get("/db/dashboard-stats?heroName=Demo%20Hero&simultaneousTableCounts=1%2C3%2C3");
    assert_eq!(stats["total_tournaments"], 4);
    assert_eq!(stats["total_hands"], 8);
    assert_eq!(get("/db/dashboard-stats?heroName=Demo%20Hero&simultaneousTables=2")["total_tournaments"], 2);
    assert_eq!(get("/db/dashboard-stats?heroName=Demo%20Hero")["total_tournaments"], 7);
    let stats = get("/db/dashboard-stats?heroName=Demo%20Hero&simultaneousTableCounts=1%2C3&buyIns=0.2%2C5");
    assert_eq!(stats["total_tournaments"], 3);
    assert!((stats["total_buy_ins"].as_f64().unwrap() - 10.2).abs() < 1e-6);
    let params = json!({"heroName":"Demo Hero", "simultaneousTableCounts":[1,3,3],"buyIns":[0.2,5]});
    let post = |path: &str| {
        let res = b.handle("POST", path, Some(params.clone()));
        assert_eq!(res.status, 200, "{path}: {}", res.body);
        res.body["data"].clone()
    };
    assert_eq!(post("/db/session-history")[0]["tournaments"], 3);
    assert_eq!(post("/db/winrate-chart").as_array().unwrap().len(), 6);
    assert_eq!(post("/db/multiplier-stats")[0]["totalCount"], 3);
    let history = post("/db/tournaments");
    assert_eq!(history["total"], 3);
    let games: Vec<_> = history["tournaments"].as_array().unwrap().iter().map(|p| p["gameId"].as_str().unwrap()).collect();
    assert!(games.contains(&"solo") && games.contains(&"peak3a") && games.contains(&"peak3c"));
    let players = post("/db/players");
    let names: Vec<_> = players.as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"solo") && names.contains(&"peak3a") && names.contains(&"peak3c") && !names.contains(&"unknown") && !names.contains(&"peak2a"));
}
