//! Every UTC date bird writes, prints, or parses, without a time library.
//!
//! The calendar math is Howard Hinnant's `civil_from_days` and
//! `days_from_civil`: <https://howardhinnant.github.io/date_algorithms.html>.
//! Both count in 400-year eras that begin on 1 March, which puts the leap day
//! last in its year, so neither needs a month table or a leap-year branch.

use std::ops::RangeInclusive;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

mod parse;

pub use parse::{parse_date_key, parse_rfc3339};

/// A UTC moment: whole seconds since the Unix epoch and the nanoseconds past
/// them. `SystemTime` cannot hold every time bird reads, because on Windows it
/// starts in 1601 and counts in steps of 100 ns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment {
    secs: i64,
    nanos: u32,
}

impl From<SystemTime> for Moment {
    fn from(t: SystemTime) -> Self {
        let (secs, nanos) = match t.duration_since(UNIX_EPOCH) {
            Ok(after) => (after.as_secs() as i64, after.subsec_nanos()),
            Err(e) => {
                let before = e.duration();
                match before.subsec_nanos() {
                    0 => (-(before.as_secs() as i64), 0),
                    nanos => (-(before.as_secs() as i64) - 1, 1_000_000_000 - nanos),
                }
            }
        };
        Self { secs, nanos }
    }
}

/// One day.
pub const DAY: Duration = Duration::from_secs(86_400);

const SECS_PER_DAY: i64 = 86_400;

/// The years a date may name: `--since` refuses a year outside them, and
/// epoch seconds outside them name no moment.
const YEARS: RangeInclusive<i64> = -262_143..=262_142;

/// `YYYY-MM-DDTHH:MM:SSZ`.
pub fn rfc3339_secs(t: impl Into<Moment>) -> String {
    format!("{}Z", date_time(t))
}

/// `YYYY-MM-DDTHH:MM:SS+00:00`, with 3, 6, or 9 fraction digits when the
/// moment is not on a whole second.
pub fn rfc3339(t: impl Into<Moment>) -> String {
    let t = t.into();
    let fraction = match t.nanos {
        0 => String::new(),
        n if n % 1_000_000 == 0 => format!(".{:03}", n / 1_000_000),
        n if n % 1_000 == 0 => format!(".{:06}", n / 1_000),
        n => format!(".{n:09}"),
    };
    format!("{}{fraction}+00:00", date_time(t))
}

/// `YYYY-MM-DD`, the year signed outside 0000 to 9999.
pub fn date(t: impl Into<Moment>) -> String {
    let (year, month, day) = civil_from_days(day_number(t));
    if (0..10_000).contains(&year) {
        format!("{year:04}-{month:02}-{day:02}")
    } else {
        format!("{year:+05}-{month:02}-{day:02}")
    }
}

/// `YYYY-MM-DD HH:MM UTC`.
pub fn minute(t: impl Into<Moment>) -> String {
    let t = t.into();
    let (hour, minute, _) = clock(t);
    format!("{} {hour:02}:{minute:02} UTC", date(t))
}

/// The UTC day `t` falls on, counted from 1970-01-01.
pub fn day_number(t: impl Into<Moment>) -> i64 {
    epoch_secs(t).div_euclid(SECS_PER_DAY)
}

/// Whole seconds since the Unix epoch, rounded down.
pub fn epoch_secs(t: impl Into<Moment>) -> i64 {
    t.into().secs
}

/// The moment `secs` after the Unix epoch, `None` past the supported years.
pub fn from_epoch_secs(secs: i64) -> Option<Moment> {
    let (year, _, _) = civil_from_days(secs.div_euclid(SECS_PER_DAY));
    YEARS.contains(&year).then_some(Moment { secs, nanos: 0 })
}

/// The UTC date of `t` as the integer `YYYYMMDD`.
pub fn date_key(t: impl Into<Moment>) -> i64 {
    let (year, month, day) = civil_from_days(day_number(t));
    year * 10_000 + month * 100 + day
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
    day_of(key / 10_000, (key % 10_000) / 100, key % 100)
}

/// The hour, minute, and second of `t`'s UTC day.
fn clock(t: Moment) -> (i64, i64, i64) {
    let secs = t.secs.rem_euclid(SECS_PER_DAY);
    (secs / 3_600, secs % 3_600 / 60, secs % 60)
}

/// `YYYY-MM-DDTHH:MM:SS`.
fn date_time(t: impl Into<Moment>) -> String {
    let t = t.into();
    let (hour, minute, second) = clock(t);
    format!("{}T{hour:02}:{minute:02}:{second:02}", date(t))
}

/// The day number of a proleptic Gregorian date, `None` when `YEARS` holds no
/// such date.
fn day_of(year: i64, month: i64, day: i64) -> Option<i64> {
    if !YEARS.contains(&year) {
        return None;
    }
    let days = days_from_civil(year, month, day);
    (civil_from_days(days) == (year, month, day)).then_some(days)
}

/// The year, month, and day `days` after 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    // 719,468 days separate 0000-03-01 from 1970-01-01.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Days from 1970-01-01 to a proleptic Gregorian date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The moment `rfc3339` names, for a test's fixed clock.
#[cfg(test)]
pub(crate) fn at(rfc3339: &str) -> SystemTime {
    let moment = parse_rfc3339(rfc3339).expect("test: an RFC 3339 time");
    let secs = u64::try_from(moment.secs).expect("test: a time after 1970");
    UNIX_EPOCH + Duration::new(secs, moment.nanos)
}

#[cfg(test)]
mod tests;
