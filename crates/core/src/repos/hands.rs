//! Writing hands, their players and their stat flags.

use rusqlite::{params, Connection};
use serde_json::Value;

use crate::models::{HandAnalytics, ParsedHand, PlayerInfo};
use crate::stats::custom::store as custom_stats;
use crate::stats::store::{self, PlayerFacts};
use crate::Result;

/// A parsed hand with everything computed at import time.
pub struct ImportedHand {
    pub hand: ParsedHand,
    pub analytics: HandAnalytics,
    /// Stat flags of every player, in seating order.
    pub flags: Vec<(String, PlayerFacts)>,
}

#[derive(Default)]
pub struct BatchCounts {
    pub inserted: usize,
    pub replaced: usize,
    pub rejected: usize,
}

impl BatchCounts {
    pub fn written(&self) -> usize {
        self.inserted + self.replaced
    }
}

/// Publish counts only after hands, players and flags have committed together.
pub fn insert_batch(conn: &mut Connection, items: &[ImportedHand]) -> Result<BatchCounts> {
    if items.is_empty() {
        return Ok(BatchCounts::default());
    }
    let tx = conn.transaction()?;
    let counts = write_batch(&tx, items)?;
    tx.commit()?;
    Ok(counts)
}

fn write_batch(tx: &Connection, items: &[ImportedHand]) -> Result<BatchCounts> {
    let mut counts = BatchCounts::default();
    // REPLACE reports one change even for an existing key. Read in this transaction
    // so a repeated id earlier in the same batch is visible too.
    let mut exists = tx.prepare_cached("SELECT EXISTS(SELECT 1 FROM hands WHERE id = ?1)")?;
    let custom = custom_stats::load_all(tx)?;
    {
        let mut hand_stmt = tx.prepare_cached(
            "INSERT OR REPLACE INTO hands (
                id, game_id, hand_id, room, game_mode, game_type, game_name,
                prize_pool, multiplier, buy_in, date_time, table_id, blinds,
                total_pot, rake, preflop_action,
                flop, flop_action, turn, turn_action, river, river_action,
                showdown, result, all_in_street, went_to_showdown, player_count, position,
                limit_type, game_variant, currency, button_seat, ante, tournament_id,
                tournament_name, tournament_level, buyin_currency, rake_per_player,
                structured_actions
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36, ?37, ?38, ?39
            )",
        )?;
        let mut player_stmt = tx.prepare_cached(
            "INSERT OR REPLACE INTO player_hands (
                hand_id, player_name, position, stack, cards, investment,
                chips_won, net_profit, is_all_in, went_to_showdown,
                ev_chips, net_won_adjusted, showdown_winning, non_showdown_winning,
                equity_preflop, equity_flop, equity_turn, equity_river, cev_contribution
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        )?;

        for item in items {
            let h = &item.hand;
            let Some(id) = h.id.as_deref().filter(|id| !id.is_empty()) else {
                counts.rejected += 1;
                log::warn!("skipping a hand without id");
                continue;
            };

            // The hand's structured actions are stored the way the former backend serialised them
            // (PascalCase property names).
            let structured = h
                .structured_actions
                .as_ref()
                .map(|s| serde_json::to_value(s).map(|v| pascalize(v).to_string()))
                .transpose()?;

            let text = |v: &Option<String>| v.clone().unwrap_or_default();
            let existing: bool = exists.query_row([id], |row| row.get(0))?;
            let affected = hand_stmt.execute(params![
                id,
                text(&h.game_id),
                text(&h.hand_id),
                text(&h.room),
                text(&h.game_mode),
                text(&h.game_type),
                text(&h.game_name),
                h.prize_pool,
                h.multiplier,
                h.buy_in,
                text(&h.date_time),
                text(&h.table_id),
                text(&h.blinds),
                h.total_pot,
                h.rake,
                h.preflop_action,
                text(&h.flop),
                h.flop_action,
                text(&h.turn),
                h.turn_action,
                text(&h.river),
                h.river_action,
                h.showdown,
                h.result,
                text(&h.all_in_street),
                h.went_to_showdown,
                h.player_count,
                h.position,
                h.limit_type,
                h.game_variant,
                h.currency,
                h.button_seat,
                h.ante,
                h.tournament_id,
                h.tournament_name,
                h.tournament_level,
                h.buyin_currency,
                h.rake_per_player,
                structured,
            ])?;

            if affected == 0 {
                counts.rejected += 1;
                continue;
            }
            if existing {
                counts.replaced += 1;
            } else {
                counts.inserted += 1;
            }

            // A hand imported again replaces its players too: none of the previous rows may remain.
            tx.prepare_cached("DELETE FROM player_hands WHERE hand_id = ?1")?.execute([id])?;
            for p in h.players.iter().filter(|p| !p.name.is_empty()) {
                insert_player(&mut player_stmt, id, p, &item.analytics)?;
            }
            store::save_hand_flags(tx, id, &item.flags)?;
            if !custom.is_empty() {
                let seats: Vec<_> = item
                    .flags
                    .iter()
                    .map(|(name, facts)| {
                        let seat = h.players.iter().find(|p| p.name == *name);
                        (name.clone(), seat.map(|p| p.position.clone()).unwrap_or_default(), seat.map_or(0, |p| p.stack as i64), facts.flags)
                    })
                    .collect();
                let streets = [h.preflop_action.as_str(), h.flop_action.as_str(), h.turn_action.as_str(), h.river_action.as_str()];
                let hits = custom_stats::evaluate_hand(&custom, streets, h.blinds.as_deref().unwrap_or(""), h.player_count, &seats);
                custom_stats::save_hits(tx, id, &hits)?;
            }
        }
    }
    Ok(counts)
}

fn insert_player(
    stmt: &mut rusqlite::CachedStatement<'_>,
    hand_id: &str,
    p: &PlayerInfo,
    analytics: &HandAnalytics,
) -> Result<()> {
    // Only the hero carries computed analytics; everybody else keeps the plain result.
    let a = p.is_hero.then_some(analytics);
    let ev_chips = a.and_then(|a| a.ev_chips);
    let net_won_adjusted = a.and_then(|a| a.net_won_adjusted).unwrap_or(p.net_profit);
    let showdown_winning = a.and_then(|a| a.chips_won_showdown).unwrap_or(if p.went_to_showdown { p.net_profit } else { 0.0 });
    let non_showdown_winning =
        a.and_then(|a| a.chips_won_no_showdown).unwrap_or(if p.went_to_showdown { 0.0 } else { p.net_profit });

    stmt.execute(params![
        hand_id,
        p.name,
        p.position,
        p.stack as i64,
        p.cards,
        p.investment,
        p.chips_won,
        p.net_profit,
        p.is_all_in,
        p.went_to_showdown,
        ev_chips,
        net_won_adjusted,
        showdown_winning,
        non_showdown_winning,
        a.and_then(|a| a.equity_preflop),
        a.and_then(|a| a.equity_flop),
        a.and_then(|a| a.equity_turn),
        a.and_then(|a| a.equity_river),
        a.and_then(|a| a.cev_contribution).unwrap_or(0.0),
    ])?;
    Ok(())
}

/// camelCase keys to PascalCase, recursively.
fn pascalize(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| {
                    let mut chars = k.chars();
                    let key = chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default();
                    (key, pascalize(v))
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(pascalize).collect()),
        other => other,
    }
}

/// Removes rows an old import left without a stable hand id or date (for example a PokerTracker
/// summary file read as a hand history): re-importing rebuilds them consistently. Returns the
/// number of hands removed.
pub fn cleanup_corrupted_hands(conn: &mut Connection) -> Result<usize> {
    const CORRUPTED: &str = "SELECT id FROM hands WHERE hand_id IS NULL OR hand_id = '' OR date_time IS NULL OR date_time = ''";
    let tx = conn.transaction()?;
    tx.execute(&format!("DELETE FROM hand_player_flags WHERE hand_id IN ({CORRUPTED})"), [])?;
    tx.execute(&format!("DELETE FROM player_hands WHERE hand_id IN ({CORRUPTED})"), [])?;
    let removed = tx.execute(&format!("DELETE FROM hands WHERE id IN ({CORRUPTED})"), [])?;
    tx.commit()?;
    Ok(removed)
}

/// Wipes hands, players and stat flags (aliases are kept) and resets the autoincrement counters.
pub fn delete_all(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute_batch(
        "DELETE FROM hand_player_flags;
         DELETE FROM custom_stat_hits;
         DELETE FROM player_hands;
         DELETE FROM hands;
         DELETE FROM players;
         DELETE FROM import_files;
         DELETE FROM betclic_archive_files;",
    )?;
    // The table only exists once an AUTOINCREMENT table has been used.
    if let Err(e) = tx.execute("DELETE FROM sqlite_sequence", []) {
        log::warn!("could not reset sqlite_sequence: {e}");
    }
    tx.commit()?;
    Ok(())
}

/// Check both the storage key and legacy rows keyed differently. The immediate
/// transaction prevents a concurrent writer slipping between lookup and insert.
pub(crate) fn insert_archived(conn: &mut Connection, mut items: Vec<ImportedHand>) -> Result<usize> {
    use std::collections::HashMap;
    use crate::Error;
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let mut pending = HashMap::new();
    for item in &items {
        let id = item.hand.id.as_deref().ok_or_else(|| Error::Message("Missing Betclic ID".into()))?;
        pending.insert(id, &item.hand);
    }
    let ids = serde_json::to_string(&pending.keys().collect::<Vec<_>>())?;
    {
        let mut stmt = tx.prepare(
            "SELECT id, room, hand_id, result, (SELECT COUNT(*) FROM player_hands WHERE hand_id = hands.id) FROM hands
             WHERE id IN (SELECT value FROM json_each(?1))
                OR (room GLOB 'Betclic*' AND hand_id IN (SELECT value FROM json_each(?1)))",
        )?;
        let mut rows = stmt.query([&ids])?;
        while let Some(row) = rows.next()? {
            let storage: String = row.get(0)?;
            let room: String = row.get(1)?;
            let id: String = row.get(2)?;
            let result: String = row.get(3)?;
            let Some(hand) = pending.remove(id.as_str()) else {
                return Err(Error::Message(format!("Ambiguous stored hand {storage}")));
            };
            if pending.contains_key(storage.as_str()) || hand.room.as_deref() != Some(&room)
                || row.get::<_, usize>(4)? != hand.players.len()
                || result.trim().trim_start_matches('-').trim_start().replace("\r\n", "\n") != hand.result.trim()
            {
                return Err(Error::Message(format!("Stored history differs for {id}")));
            }
        }
    }
    let missing: std::collections::HashSet<String> = pending.keys().map(|id| id.to_string()).collect();
    items.retain(|item| item.hand.id.as_ref().is_some_and(|id| missing.contains(id)));
    let inserted = write_batch(&tx, &items)?.written();
    if inserted != missing.len() {
        return Err(Error::Message("Incomplete Betclic import".into()));
    }
    if inserted > 0 {
        let mut verify = tx.prepare(
            "SELECT COUNT(*) FROM player_hands ph JOIN hands h ON h.id = ph.hand_id
             WHERE h.id = ?1 AND h.hand_id = ?1 AND h.room = ?2 AND h.result = ?3",
        )?;
        for item in &items {
            let hand = &item.hand;
            let stored: usize = verify.query_row(params![hand.id, hand.room, hand.result], |row| row.get(0))?;
            if stored != hand.players.len() {
                return Err(Error::Message("Partial Betclic hand write".into()));
            }
        }
        super::players::update_player_stats(&tx)?;
    }
    tx.commit()?;
    Ok(inserted)
}
