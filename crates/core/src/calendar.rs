//! Calendar views of UTC hand timestamps; the stored timestamp is never rewritten.
use chrono::{Local, NaiveDate, NaiveDateTime};

pub fn local_day(utc: NaiveDateTime) -> NaiveDate {
    utc.and_utc().with_timezone(&Local).date_naive()
}

pub fn parse_utc(raw: &str) -> Option<NaiveDateTime> {
    let raw = raw.trim().strip_suffix("(UTC)").unwrap_or(raw.trim()).trim();
    ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%Y/%m/%d %H:%M:%S"]
        .iter().find_map(|fmt| NaiveDateTime::parse_from_str(raw, fmt).ok())
}

pub fn local_day_from_utc(raw: &str) -> Option<NaiveDate> {
    parse_utc(raw).map(local_day)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_utc_time_is_preserved_and_local_day_uses_zone() {
        let raw = "2027-01-01 23:13:20 (UTC)";
        let utc = parse_utc(raw).unwrap();
        assert_eq!(utc.to_string(), "2027-01-01 23:13:20");
        let paris_winter = chrono::FixedOffset::east_opt(3600).unwrap();
        assert_eq!(utc.and_utc().with_timezone(&paris_winter).date_naive(), NaiveDate::from_ymd_opt(2027, 1, 2).unwrap());
        assert_eq!(local_day_from_utc(raw), Some(utc.and_utc().with_timezone(&Local).date_naive()));
    }
}
