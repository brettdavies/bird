//! Every UTC date bird writes, prints, or parses.

use std::time::SystemTime;

use chrono::{DateTime, Datelike, NaiveDate, SecondsFormat, Timelike, Utc};

/// One day.
pub const DAY: std::time::Duration = std::time::Duration::from_secs(86_400);

fn utc(t: SystemTime) -> DateTime<Utc> {
    DateTime::from(t)
}

/// `YYYY-MM-DDTHH:MM:SSZ`.
pub fn rfc3339_secs(t: SystemTime) -> String {
    utc(t).to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// `YYYY-MM-DDTHH:MM:SS+00:00`, with 3, 6, or 9 fraction digits when the
/// moment is not on a whole second.
pub fn rfc3339(t: SystemTime) -> String {
    utc(t).to_rfc3339()
}

/// `YYYY-MM-DD`.
pub fn date(t: SystemTime) -> String {
    utc(t).format("%Y-%m-%d").to_string()
}

/// `YYYY-MM-DD HH:MM UTC`.
pub fn minute(t: SystemTime) -> String {
    utc(t).format("%Y-%m-%d %H:%M UTC").to_string()
}

/// The UTC day `t` falls on, counted from 1970-01-01.
pub fn day_number(t: SystemTime) -> i64 {
    epoch_secs(t).div_euclid(86_400)
}

/// Whole seconds since the Unix epoch, rounded down.
pub fn epoch_secs(t: SystemTime) -> i64 {
    utc(t).timestamp()
}

/// The moment `secs` after the Unix epoch, `None` past the supported years.
pub fn from_epoch_secs(secs: i64) -> Option<SystemTime> {
    DateTime::from_timestamp(secs, 0).map(SystemTime::from)
}

/// The UTC date of `t` as the integer `YYYYMMDD`.
pub fn date_key(t: SystemTime) -> i64 {
    let d = utc(t).date_naive();
    i64::from(d.year()) * 10_000 + i64::from(d.month()) * 100 + i64::from(d.day())
}

/// A `YYYYMMDD` key as `YYYY-MM-DD`.
pub fn date_key_display(key: i64) -> String {
    format!(
        "{}-{:02}-{:02}",
        key / 10_000,
        (key % 10_000) / 100,
        key % 100
    )
}

/// The UTC day a `YYYYMMDD` key names, `None` when it names no date.
pub fn date_key_day(key: i64) -> Option<i64> {
    let date = NaiveDate::from_ymd_opt(
        (key / 10_000) as i32,
        ((key % 10_000) / 100) as u32,
        (key % 100) as u32,
    )?;
    Some((date - NaiveDate::from_ymd_opt(1970, 1, 1)?).num_days())
}

/// The moment an RFC 3339 time names, `None` for any other text.
pub fn parse_rfc3339(s: &str) -> Option<SystemTime> {
    let t = DateTime::parse_from_rfc3339(s).ok()?.with_timezone(&Utc);
    // A leap second has no `SystemTime`, so it stays on the second before.
    let t = t.with_nanosecond(t.nanosecond() % 1_000_000_000)?;
    Some(SystemTime::from(t))
}

/// A `YYYY-MM-DD` date as its `YYYYMMDD` key, or why it is refused.
pub fn parse_date_key(s: &str) -> Result<i64, String> {
    let date = NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|e| e.to_string())?;
    date.format("%Y%m%d")
        .to_string()
        .parse()
        .map_err(|e: std::num::ParseIntError| e.to_string())
}

/// The moment `rfc3339` names, for a test's fixed clock.
#[cfg(test)]
pub(crate) fn at(rfc3339: &str) -> SystemTime {
    parse_rfc3339(rfc3339).expect("test: an RFC 3339 time")
}

#[cfg(test)]
mod tests;
