use std::collections::{BTreeSet, HashMap};

use chrono::NaiveDateTime;
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Averages {
    spins_per_day: Option<f64>,
    profit_per_day: Option<f64>,
    ev_profit_per_day: Option<f64>,
    spins_per_hour: Option<f64>,
    profit_per_hour: Option<f64>,
    ev_profit_per_hour: Option<f64>,
    active_play_minutes: Option<i64>,
}

/// Counts the union of observed tournament intervals rather than the elapsed session time.
pub(crate) fn observed_play_milliseconds<'a>(
    hands: impl Iterator<Item = (&'a str, &'a str, NaiveDateTime)>,
) -> i64 {
    let mut by_game = HashMap::new();
    for (room, game, time) in hands {
        if game.trim().is_empty() {
            continue;
        }
        let (start, end) = by_game.entry((room, game)).or_insert((time, time));
        *start = (*start).min(time);
        *end = (*end).max(time);
    }
    let mut intervals: Vec<_> = by_game.into_values().filter(|(start, end)| start < end).collect();
    intervals.sort_unstable();
    let mut milliseconds = 0;
    let mut current: Option<(NaiveDateTime, NaiveDateTime)> = None;
    for (start, end) in intervals {
        current = match current {
            Some((first, last)) if start <= last => Some((first, last.max(end))),
            Some((first, last)) => {
                milliseconds += (last - first).num_milliseconds();
                Some((start, end))
            }
            None => Some((start, end)),
        };
    }
    milliseconds + current.map_or(0, |(start, end)| (end - start).num_milliseconds())
}

pub(crate) fn averages(
    sessions: impl Iterator<Item = (NaiveDateTime, NaiveDateTime)>,
    active_milliseconds: i64,
    spins: i64,
    profit: f64,
    ev_profit: f64,
) -> Averages {
    let mut days = BTreeSet::new();
    for (start, end) in sessions {
        // With gaps capped at two hours, every intervening date has a hand.
        days.extend(crate::calendar::local_day(start).iter_days().take_while(|day| *day <= crate::calendar::local_day(end)));
    }
    let hours = active_milliseconds as f64 / chrono::Duration::hours(1).num_milliseconds() as f64;
    let per_day = |value: f64| (!days.is_empty()).then(|| value / days.len() as f64);
    let per_hour = |value: f64| (hours > 0.0).then(|| value / hours);
    Averages {
        spins_per_day: per_day(spins as f64),
        profit_per_day: per_day(profit),
        ev_profit_per_day: per_day(ev_profit),
        spins_per_hour: per_hour(spins as f64),
        profit_per_hour: per_hour(profit),
        ev_profit_per_hour: per_hour(ev_profit),
        active_play_minutes: (active_milliseconds > 0)
            .then(|| (active_milliseconds + 30_000) / 60_000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, NaiveDate};

    #[test]
    fn averages_count_shared_dates_once_and_exclude_session_breaks() {
        let start = chrono::TimeZone::from_local_datetime(&chrono::Local, &NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(23, 30, 0).unwrap()).single().unwrap().naive_utc();
        let later = start + Duration::hours(6);
        let sessions = [(start, start + Duration::hours(1)), (later, later + Duration::minutes(30))];
        let result = averages(sessions.into_iter(), Duration::minutes(90).num_milliseconds(), 12, -6.0, 9.0);
        assert_eq!(result.spins_per_day, Some(6.0));
        assert_eq!(result.profit_per_day, Some(-3.0));
        assert_eq!(result.ev_profit_per_day, Some(4.5));
        assert_eq!(result.spins_per_hour, Some(8.0));
        assert_eq!(result.profit_per_hour, Some(-4.0));
        assert_eq!(result.ev_profit_per_hour, Some(6.0));
    }

    #[test]
    fn hourly_rates_exclude_breaks_and_count_simultaneous_tables_once() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(11, 0, 0).unwrap();
        let at = |minute| start + Duration::minutes(minute);
        let hands = [
            ("Room A", "shared", at(10)),
            ("Room A", "shared", at(0)),
            ("Room B", "overlap", at(5)),
            ("Room B", "overlap", at(15)),
            ("Room B", "shared", at(45)),
            ("Room B", "shared", at(60)),
            ("Room B", "one hand", at(88)),
            ("Room B", "", at(89)),
            ("Room B", "", at(109)),
        ];
        let active = observed_play_milliseconds(hands.into_iter());
        assert_eq!(active, Duration::minutes(30).num_milliseconds());
        let result = averages([(start, at(109))].into_iter(), active, 4, 2.0, 3.0);
        assert_eq!(result.spins_per_hour, Some(8.0));
        assert_eq!(result.profit_per_hour, Some(4.0));
        assert_eq!(result.ev_profit_per_hour, Some(6.0));
        assert_eq!(result.active_play_minutes, Some(30));
        assert_eq!(result.profit_per_day, Some(2.0));
    }

    #[test]
    fn missing_play_time_has_no_hourly_average() {
        let time = NaiveDateTime::default();
        let result = averages([(time, time)].into_iter(), 0, 1, 0.0, -2.0);
        assert_eq!(result.spins_per_day, Some(1.0));
        assert_eq!(result.spins_per_hour, None);
        assert_eq!(result.profit_per_hour, None);
        assert_eq!(result.ev_profit_per_hour, None);
        assert_eq!(result.ev_profit_per_day, Some(-2.0));
        assert_eq!(averages(std::iter::empty(), 0, 0, 0.0, 0.0).ev_profit_per_day, None);
    }
}
