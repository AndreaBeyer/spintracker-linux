//! End-to-end import of the sample hand histories into a real database.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use spintracker_core::db::Database;
use spintracker_core::engines::analytics::AnalyticsCalculator;
use spintracker_core::models::ImportProgress;
use spintracker_core::services::Importer;
use spintracker_core::stats::flags::Flag;
use spintracker_core::stats::store;

struct Fixture {
    _dir: tempfile::TempDir,
    db: Arc<Database>,
    importer: Importer,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Database::open(dir.path().join("import.db")).unwrap());
    let importer = Importer::new(db.clone(), Arc::new(AnalyticsCalculator::default()));
    Fixture { _dir: dir, db, importer }
}

fn sample(room: &str, file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/exemple-data").join(room).join(file)
}

fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

fn run(f: &Fixture, path: &Path) -> (spintracker_core::services::ImportSummary, Vec<ImportProgress>) {
    let events = Mutex::new(Vec::new());
    let summary = f.importer.import_file(path, &AtomicBool::new(false), |p| events.lock().unwrap().push(p)).unwrap();
    (summary, events.into_inner().unwrap())
}

#[test]
fn winamax_import_applies_summaries_and_is_idempotent() {
    let f = fixture();
    let file = sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt");

    let (summary, events) = run(&f, &file);
    assert_eq!((summary.imported, summary.skipped), (summary.total_found, 0));
    assert!(summary.imported > 5);

    let last = events.last().unwrap();
    assert!(last.success && last.percent == 100 && last.hands_imported == summary.imported, "{last:?}");
    assert_eq!(events.first().unwrap().message, "Initializing pipeline...");

    let conn = f.db.conn().unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM hands") as usize, summary.imported);
    assert_eq!(
        count(&conn, "SELECT COUNT(*) FROM hand_player_flags"),
        count(&conn, "SELECT COUNT(*) FROM player_hands"),
        "one flag row per stored player"
    );
    assert!(count(&conn, "SELECT COUNT(*) FROM players") >= 3);

    // The summary file next to the history supplies position, prize pool and the multiplier.
    let (position, prize_pool, buy_in, multiplier): (i64, f64, f64, i64) = conn
        .query_row("SELECT position, prize_pool, buy_in, multiplier FROM hands LIMIT 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap();
    assert_eq!((position, prize_pool, buy_in, multiplier), (2, 3.0, 1.0, 3));

    // Importing again replaces the rows: nothing is duplicated.
    drop(conn);
    let (again, events) = run(&f, &file);
    assert_eq!((again.imported, again.duplicates, again.skipped), (0, summary.imported, 0));
    let last = events.last().unwrap();
    assert_eq!((last.hands_imported, last.hands_duplicates, last.hands_skipped), (0, summary.imported, 0));
    let conn = f.db.conn().unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM hands") as usize, summary.imported);
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM player_hands"), count(&conn, "SELECT COUNT(*) FROM hand_player_flags"));
}

#[test]
fn manual_reimport_reports_all_307_existing_hands_after_enrichment() {
    let f = fixture();
    let text = std::fs::read_to_string(sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt")).unwrap();
    let header = "Winamax Poker - Tournament";
    let first = text.split(header).nth(1).unwrap();
    let id = first.split("HandId: #").nth(1).unwrap().split_whitespace().next().unwrap();
    let path = f._dir.path().join("history.txt");
    let history: String = (1..=307).map(|n| format!("{header}{}", first.replace(id, &n.to_string()))).collect();
    std::fs::write(&path, history).unwrap();
    let import = || {
        let results = f.importer.import_files(std::slice::from_ref(&path), &AtomicBool::new(false), |_, _| {}).unwrap();
        results.into_iter().next().unwrap().unwrap()
    };
    assert_eq!(import().imported, 307);
    f.db.conn().unwrap().execute("UPDATE hands SET blinds = ''", []).unwrap();
    let summary = import();
    assert_eq!((summary.imported, summary.duplicates, summary.skipped), (0, 307, 0));
    assert_eq!(count(&f.db.conn().unwrap(), "SELECT COUNT(*) FROM hands WHERE blinds <> ''"), 307);
}

#[test]
fn rolled_back_batch_never_reports_new_hands() {
    let f = fixture();
    let file = sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt");
    f.db.conn().unwrap().execute_batch(
        "CREATE TRIGGER stop_batch BEFORE INSERT ON hands
         WHEN EXISTS (SELECT 1 FROM hands) BEGIN SELECT RAISE(ABORT, 'test rollback'); END;",
    ).unwrap();
    let mut events = Vec::new();
    let result = f.importer.import_file(&file, &AtomicBool::new(false), |event| events.push(event));
    assert!(result.unwrap_err().to_string().contains("test rollback"));
    assert!(events.iter().all(|event| !event.success && event.hands_imported == 0));
    assert_eq!(count(&f.db.conn().unwrap(), "SELECT COUNT(*) FROM hands"), 0);
}

#[test]
fn mixed_import_counts_replacements_and_rejections_separately() {
    let f = fixture();
    let file = sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt");
    let text = std::fs::read_to_string(file).unwrap();
    let header = "Winamax Poker - Tournament";
    let mut hands = text.split(header).skip(1);
    let first = hands.next().unwrap();
    let second = hands.next().unwrap();
    let path = f._dir.path().join("mixed.txt");
    std::fs::write(&path, format!("{header}{first}")).unwrap();
    assert_eq!(run(&f, &path).0.imported, 1);

    // Simulate a rejected write without changing the parser's fallback id rules.
    f.db.conn().unwrap().execute_batch(
        "CREATE TRIGGER reject_missing_hand_number BEFORE INSERT ON hands
         WHEN NEW.hand_id = '' BEGIN SELECT RAISE(IGNORE); END;",
    ).unwrap();
    let mixed = format!("{header}{first}{header}{second}{header}{second}{header} invalid\n");
    std::fs::write(&path, mixed).unwrap();
    let (summary, events) = run(&f, &path);
    assert_eq!((summary.imported, summary.duplicates, summary.skipped), (1, 2, 1));
    assert_eq!(events.last().unwrap().total_hands, 4);
    assert_eq!(count(&f.db.conn().unwrap(), "SELECT COUNT(*) FROM hands"), 2);
}

#[test]
fn betclic_import_reproduces_the_expected_totals() {
    let f = fixture();
    for name in ["21793509_ExportHH_2026-1-2.txt", "21793509_ExportHH_2026-1-3.txt"] {
        let path = sample("Betclic", name);
        assert_eq!(f.importer.count_hands(&path).unwrap() > 0, true);
        run(&f, &path);
    }
    let conn = f.db.conn().unwrap();
    assert_eq!(count(&conn, "SELECT COUNT(*) FROM hands"), 4416, "expected hand count");
    assert_eq!(count(&conn, "SELECT COUNT(DISTINCT game_id) FROM hands"), 300, "expected tournaments");

    let (won, net_expected): (f64, f64) = conn
        .query_row(
            "SELECT SUM(net_profit), SUM(net_won_adjusted) FROM player_hands WHERE player_name = 'jmenfouu'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(won.round() as i64, 28500, "chips won");
    assert!((net_expected.round() - 25786.0).abs() <= 2.0, "net expected chips won {net_expected}");

    let (hands, profit): (i64, f64) = conn
        .query_row("SELECT total_hands, total_profit FROM players WHERE name = 'jmenfouu'", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!(hands, 4416);
    assert_eq!(profit.round() as i64, 28500);

    // The hero's flags are queryable: 4416 hands, a plausible VPIP.
    let vpip: i64 = count(
        &conn,
        &format!(
            "SELECT COUNT(*) FROM hand_player_flags WHERE player_name = 'jmenfouu' AND ({}) != 0",
            spintracker_core::stats::registry::flag_condition("hand_player_flags", Flag::Vpip)
        ),
    );
    assert!((1000..4416).contains(&vpip), "vpip hands {vpip}");
}

#[test]
fn unibet_import_detects_the_hero_and_reads_summaries() {
    let f = fixture();
    let file = sample("Unibet", "H20260512 T83498893 €10 Power Spin €9.30 + €0.70 No Limit Holdem.txt");
    let (summary, _) = run(&f, &file);
    assert!(summary.imported > 0);

    let conn = f.db.conn().unwrap();
    let (position, prize_pool, buy_in, multiplier): (i64, f64, f64, i64) = conn
        .query_row("SELECT position, prize_pool, buy_in, multiplier FROM hands LIMIT 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap();
    assert_eq!((position, prize_pool, multiplier), (3, 30.0, 3));
    assert!((buy_in - 10.0).abs() < 1e-9, "the entry cost includes the fee");

    // The file's most frequently dealt player is the hero: every hand has hero analytics.
    let hero = "AA2Spew2Brok[Unibet_b3081becc3e7563f]";
    let hero_rows = count(&conn, &format!("SELECT COUNT(*) FROM player_hands WHERE player_name = '{hero}'"));
    assert_eq!(hero_rows as usize, summary.imported);
}

#[test]
fn counting_hands_and_unknown_files() {
    let f = fixture();
    let betclic = sample("Betclic", "21793509_ExportHH_2026-1-2.txt");
    let parsed = {
        use spintracker_core::parsers::{BetclicParser, HandParser};
        BetclicParser.parse_file(&String::from_utf8_lossy(&std::fs::read(&betclic).unwrap())).hands.len()
    };
    assert_eq!(f.importer.count_hands(&betclic).unwrap(), parsed);
    assert_eq!(f.importer.count_hands(Path::new("does-not-exist.txt")).unwrap(), 0);

    let junk = f._dir.path().join("junk.txt");
    std::fs::write(&junk, "this is not a hand history").unwrap();
    assert_eq!(f.importer.count_hands(&junk).unwrap(), 0);
    let err = f.importer.import_file(&junk, &AtomicBool::new(false), |_| {}).unwrap_err();
    assert!(err.to_string().contains("Could not detect hand history format"));
    assert!(f.importer.import_file(Path::new("does-not-exist.txt"), &AtomicBool::new(false), |_| {}).is_err());
}

#[test]
fn a_cancelled_import_writes_nothing_and_reports_it() {
    let f = fixture();
    let cancel = AtomicBool::new(true);
    let mut last = None;
    let summary = f
        .importer
        .import_file(&sample("Betclic", "21793509_ExportHH_2026-1-2.txt"), &cancel, |p| last = Some(p))
        .unwrap();
    assert!(summary.cancelled);
    assert_eq!(summary.imported, 0);
    assert_eq!(last.unwrap().message, "Import cancelled");
    assert_eq!(count(&f.db.conn().unwrap(), "SELECT COUNT(*) FROM hands"), 0);
}

#[test]
fn stale_winamax_rows_are_removed_before_an_import() {
    let f = fixture();
    {
        let conn = f.db.conn().unwrap();
        conn.execute("INSERT INTO hands (id, room, hand_id, date_time) VALUES ('stale', 'Winamax', '', '')", []).unwrap();
        conn.execute("INSERT INTO player_hands (hand_id, player_name) VALUES ('stale', 'ghost')", []).unwrap();
        store::backfill(&mut f.db.conn().unwrap(), |_, _| {}).unwrap();
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM hand_player_flags WHERE hand_id = 'stale'"), 1);
    }
    run(&f, &sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt"));
    let conn = f.db.conn().unwrap();
    for table in ["hands", "player_hands", "hand_player_flags"] {
        let column = if table == "hands" { "id" } else { "hand_id" };
        assert_eq!(count(&conn, &format!("SELECT COUNT(*) FROM {table} WHERE {column} = 'stale'")), 0, "{table}");
    }
}

#[test]
fn importing_a_series_of_files_matches_importing_them_one_by_one() {
    let files = vec![
        sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt"),
        sample("Winamax", "does-not-exist.txt"),
    ];

    let single = fixture();
    let (expected, _) = run(&single, &files[0]);

    let batch = fixture();
    let progress_files = Mutex::new(Vec::new());
    let results = batch
        .importer
        .import_files(&files, &AtomicBool::new(false), |index, _| progress_files.lock().unwrap().push(index))
        .unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].as_ref().unwrap().imported, expected.imported);
    assert!(results[1].is_err(), "a missing file is reported without stopping the series");
    assert_eq!(progress_files.into_inner().unwrap().first(), Some(&0));

    let totals = |f: &Fixture| {
        let conn = f.db.conn().unwrap();
        (
            count(&conn, "SELECT COUNT(*) FROM hands"),
            count(&conn, "SELECT COUNT(*) FROM players"),
            count(&conn, "SELECT SUM(total_hands) FROM players"),
            count(&conn, "SELECT COUNT(*) FROM hands WHERE prize_pool > 0"),
        )
    };
    assert_eq!(totals(&batch), totals(&single), "player totals and summaries are the same");
    assert_eq!(batch.importer.count_hands_in(&files[..1]), expected.total_found as u64);
}

#[test]
fn betclic_export_without_dashed_dividers_is_split_into_hands() {
    let f = fixture();
    let original = sample("Betclic", "21793509_ExportHH_2026-1-2.txt");
    let text = std::fs::read_to_string(&original).unwrap();
    assert!(text.lines().any(|l| l.starts_with("------------")), "the sample uses the dashed layout");

    // The current HandsExport layout: hands follow each other with no dashed line.
    let stripped: String = text.lines().filter(|l| !l.starts_with("------------")).map(|l| format!("{l}\n")).collect();
    let path = f._dir.path().join("Betclic_HandsExport_test.txt");
    std::fs::write(&path, stripped).unwrap();

    let expected = f.importer.count_hands(&original).unwrap();
    assert!(expected > 1);
    assert_eq!(f.importer.count_hands(&path).unwrap(), expected);
    let (summary, _) = run(&f, &path);
    assert_eq!(summary.imported, expected);
}

const POKER_TRACKER_SUMMARY: &str = "PokerTracker 4 Tournament Summary\nSite: Winamax\nGame: Holdem\nTournament #: 1096047576\nStarted: 2026/04/15 13:49:33\nFinished: 2026/04/15 13:57:11\nBuyin: €0.93\nFee: €0.07\nPrize Pool: €3.00\nInitial Stack: 0\nTable Type: STT (3 max) Hyper-Turbo SNG LOTTERY\nTourney Type: No Limit\nPlayers: 3\n\nPlace: 1, Player: riickyy777, Won: €3.00,\nPlace: 2, Player: Nelfrot-YT, Won: €0.00,\nPlace: 3, Player: CG_Boss2336, Won: €0.00,\n";

#[test]
fn poker_tracker_summaries_give_the_prize_and_are_never_imported_as_hands() {
    let f = fixture();
    let folder = tempfile::tempdir().unwrap();
    let hands = folder.path().join("Winamax_HandsExport_tourney_00001.txt");
    std::fs::copy(sample("Winamax", "20260415_Expresso(1096047576)_real_holdem_no-limit.txt"), &hands).unwrap();
    let summary = folder.path().join("T#1096047576 - €0.93+€0.07 - 20260415 - Summary.txt");
    std::fs::write(&summary, POKER_TRACKER_SUMMARY).unwrap();

    // The summary alone holds no hand.
    let (alone, _) = run(&f, &summary);
    assert_eq!((alone.imported, alone.total_found), (0, 0));
    assert_eq!(f.importer.count_hands(&summary).unwrap(), 0);
    assert_eq!(count(&f.db.conn().unwrap(), "SELECT COUNT(*) FROM hands"), 0);

    // The hands take their prize pool, entry cost, multiplier and the hero's place from it.
    let (imported, _) = run(&f, &hands);
    assert!(imported.imported > 5);
    let conn = f.db.conn().unwrap();
    let (position, prize_pool, buy_in, multiplier): (i64, f64, f64, i64) = conn
        .query_row("SELECT position, prize_pool, buy_in, multiplier FROM hands LIMIT 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap();
    assert_eq!((position, prize_pool, buy_in, multiplier), (2, 3.0, 1.0, 3));
}
