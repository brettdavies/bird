//! The two forms bird reads: an RFC 3339 time and a `YYYY-MM-DD` date.

use std::ops::RangeInclusive;

use super::{Moment, SECS_PER_DAY, YEARS, day_of};

/// The moment an RFC 3339 time names, `None` for any other text. The date and
/// time may be split by `T`, `t`, or a space, and an offset may be signed with
/// U+2212. A leap second reads as the second before it, so it stays in its
/// minute and day.
pub fn parse_rfc3339(s: &str) -> Option<Moment> {
    let (head, mut rest) = s.as_bytes().split_at_checked(19)?;
    if [head[4], head[7], head[13], head[16]] != *b"--::" || !b"Tt ".contains(&head[10]) {
        return None;
    }
    let field = |from: usize, to: usize| number(&head[from..to]);
    let days = day_of(field(0, 4)?, field(5, 7)?, field(8, 10)?)?;
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let mut nanos = 0;
    if let Some(fraction) = rest.strip_prefix(b".") {
        let len = fraction.iter().take_while(|b| b.is_ascii_digit()).count();
        if len == 0 {
            return None;
        }
        let kept = len.min(9);
        nanos = number(&fraction[..kept])? * 10_i64.pow(9 - kept as u32);
        rest = &fraction[len..];
    }
    let secs = days * SECS_PER_DAY + hour * 3_600 + minute * 60 + second.min(59);
    Some(Moment {
        secs: secs - offset(rest)?,
        nanos: u32::try_from(nanos).ok()?,
    })
}

/// A `YYYY-MM-DD` date as its `YYYYMMDD` key, or why it is refused.
/// Whitespace may precede each number, a month or day may be one digit, and a
/// year may be short, or signed and long.
pub fn parse_date_key(s: &str) -> Result<i64, &'static str> {
    let s = s.trim_start();
    let (sign, unsigned) = match s.as_bytes().first() {
        Some(b'-') => (-1, &s[1..]),
        Some(b'+') => (1, &s[1..]),
        _ => (1, s),
    };
    let signed = unsigned.len() < s.len();
    let (year, rest) = leading_digits(unsigned).ok_or("year must be a number")?;
    if !signed && year.len() > 4 {
        return Err("year has more than four digits");
    }
    let year = year
        .parse::<i64>()
        .ok()
        .map(|year| sign * year)
        .filter(|year| YEARS.contains(year))
        .ok_or("year is out of range")?;
    let rest = rest
        .strip_prefix('-')
        .ok_or("expected '-' after the year")?;
    let (month, rest) = short_number(rest, 1..=12).ok_or("month must be 01-12")?;
    let rest = rest
        .strip_prefix('-')
        .ok_or("expected '-' after the month")?;
    let (day, rest) = short_number(rest, 1..=31).ok_or("day must be 01-31")?;
    if !rest.is_empty() {
        return Err("unexpected text after the day");
    }
    day_of(year, month, day).ok_or("that month has no such day")?;
    // A year before 0 negates the whole key, month and day included.
    let key = year.abs() * 10_000 + month * 100 + day;
    Ok(if year < 0 { -key } else { key })
}

/// Splits off the leading digits, `None` when there are none.
fn leading_digits(s: &str) -> Option<(&str, &str)> {
    let len = s.bytes().take_while(u8::is_ascii_digit).count();
    (len > 0).then(|| s.split_at(len))
}

/// Splits off a one or two digit number in `range`, after any whitespace.
fn short_number(s: &str, range: RangeInclusive<i64>) -> Option<(i64, &str)> {
    let (digits, rest) = leading_digits(s.trim_start())?;
    let n = digits.parse().ok().filter(|n| range.contains(n))?;
    (digits.len() <= 2).then_some((n, rest))
}

/// The value of `digits`, `None` unless every byte is an ASCII digit.
fn number(digits: &[u8]) -> Option<i64> {
    digits.iter().try_fold(0, |n, d| {
        d.is_ascii_digit().then(|| n * 10 + i64::from(d - b'0'))
    })
}

/// The seconds east of UTC that `Z` or `±HH:MM` names.
fn offset(zone: &[u8]) -> Option<i64> {
    if zone == b"Z" || zone == b"z" {
        return Some(0);
    }
    let (sign, clock) = match zone.strip_prefix(b"+") {
        Some(clock) => (1, clock),
        None => {
            let minus = "\u{2212}".as_bytes();
            let clock = zone
                .strip_prefix(b"-")
                .or_else(|| zone.strip_prefix(minus))?;
            (-1, clock)
        }
    };
    let &[h1, h2, b':', m1, m2] = clock else {
        return None;
    };
    let (hours, minutes) = (number(&[h1, h2])?, number(&[m1, m2])?);
    (hours <= 23 && minutes <= 59).then_some(sign * (hours * 3_600 + minutes * 60))
}
