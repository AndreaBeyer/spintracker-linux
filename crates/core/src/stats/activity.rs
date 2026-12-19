use std::collections::BTreeSet;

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
}

pub(crate) fn averages(
    sessions: impl Iterator<Item = (NaiveDateTime, NaiveDateTime)>,
    spins: i64,
    profit: f64,
    ev_profit: f64,
) -> Averages {
    let mut days = BTreeSet::new();
    let mut milliseconds = 0;
    for (start, end) in sessions {
        // With gaps capped at two hours, every intervening date has a hand.
        days.extend(start.date().iter_days().take_while(|day| *day <= end.date()));
        milliseconds += (end - start).num_milliseconds();
    }
    let hours = milliseconds as f64 / chrono::Duration::hours(1).num_milliseconds() as f64;
    let per_day = |value: f64| (!days.is_empty()).then(|| value / days.len() as f64);
    let per_hour = |value: f64| (hours > 0.0).then(|| value / hours);
    Averages {
        spins_per_day: per_day(spins as f64),
        profit_per_day: per_day(profit),
        ev_profit_per_day: per_day(ev_profit),
        spins_per_hour: per_hour(spins as f64),
        profit_per_hour: per_hour(profit),
        ev_profit_per_hour: per_hour(ev_profit),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, NaiveDate};

    #[test]
    fn averages_count_shared_dates_once_and_exclude_session_breaks() {
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(23, 30, 0).unwrap();
        let later = start + Duration::hours(6);
        let sessions = [(start, start + Duration::hours(1)), (later, later + Duration::minutes(30))];
        let result = averages(sessions.into_iter(), 12, -6.0, 9.0);
        assert_eq!(result.spins_per_day, Some(6.0));
        assert_eq!(result.profit_per_day, Some(-3.0));
        assert_eq!(result.ev_profit_per_day, Some(4.5));
        assert_eq!(result.spins_per_hour, Some(8.0));
        assert_eq!(result.profit_per_hour, Some(-4.0));
        assert_eq!(result.ev_profit_per_hour, Some(6.0));
    }

    #[test]
    fn missing_play_time_has_no_hourly_average() {
        let time = NaiveDateTime::default();
        let result = averages([(time, time)].into_iter(), 1, 0.0, -2.0);
        assert_eq!(result.spins_per_day, Some(1.0));
        assert_eq!(result.spins_per_hour, None);
        assert_eq!(result.profit_per_hour, None);
        assert_eq!(result.ev_profit_per_hour, None);
        assert_eq!(result.ev_profit_per_day, Some(-2.0));
        assert_eq!(averages(std::iter::empty(), 0, 0.0, 0.0).ev_profit_per_day, None);
    }
}
