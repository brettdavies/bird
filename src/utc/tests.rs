use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::*;

/// The moment `secs` and `nanos` after the epoch, before it when negative.
fn moment(secs: i64, nanos: u32) -> SystemTime {
    let whole = Duration::from_secs(secs.unsigned_abs());
    let base = if secs < 0 {
        UNIX_EPOCH - whole
    } else {
        UNIX_EPOCH + whole
    };
    base + Duration::from_nanos(u64::from(nanos))
}

#[test]
fn a_moment_formats_in_every_form_bird_writes() {
    for (secs, stamp, key, day) in [
        (0, "1970-01-01T00:00:00", 19700101, 0),
        (-1, "1969-12-31T23:59:59", 19691231, -1),
        (951_782_400, "2000-02-29T00:00:00", 20000229, 11016),
        (1_709_208_000, "2024-02-29T12:00:00", 20240229, 19782),
        (1_767_225_599, "2025-12-31T23:59:59", 20251231, 20453),
        (1_767_225_600, "2026-01-01T00:00:00", 20260101, 20454),
        (4_107_542_400, "2100-03-01T00:00:00", 21000301, 47541),
        (-61_344_000_000, "0026-02-01T00:00:00", 260201, -710000),
        (-62_167_219_201, "-0001-12-31T23:59:59", -8769, -719529),
        (253_402_300_800, "+10000-01-01T00:00:00", 100000101, 2932897),
    ] {
        let t = moment(secs, 0);
        let (date_part, time_part) = stamp.split_once('T').expect("test");
        assert_eq!(rfc3339_secs(t), format!("{stamp}Z"), "{secs}");
        assert_eq!(rfc3339(t), format!("{stamp}+00:00"), "{secs}");
        assert_eq!(date(t), date_part, "{secs}");
        assert_eq!(
            minute(t),
            format!("{date_part} {} UTC", &time_part[..5]),
            "{secs}"
        );
        assert_eq!(epoch_secs(t), secs, "{secs}");
        assert_eq!(date_key(t), key, "{secs}");
        assert_eq!(day_number(t), day, "{secs}");
    }
}

#[test]
fn a_fraction_prints_as_three_six_or_nine_digits() {
    for (nanos, fraction) in [
        (0, ""),
        (500_000_000, ".500"),
        (123_000_000, ".123"),
        (1_000_000, ".001"),
        (123_456_000, ".123456"),
        (1_000, ".000001"),
        (123_456_789, ".123456789"),
        (100, ".000000100"),
        (1, ".000000001"),
    ] {
        let t = moment(1_767_225_599, nanos);
        assert_eq!(rfc3339(t), format!("2025-12-31T23:59:59{fraction}+00:00"));
        assert_eq!(rfc3339_secs(t), "2025-12-31T23:59:59Z");
    }
}

#[test]
fn a_moment_before_the_epoch_rounds_down() {
    let t = UNIX_EPOCH - Duration::from_millis(500);
    assert_eq!(rfc3339(t), "1969-12-31T23:59:59.500+00:00");
    assert_eq!(epoch_secs(t), -1);
    assert_eq!(day_number(t), -1);
}

#[test]
fn seconds_past_the_supported_years_name_no_moment() {
    let last = 8_210_266_876_799;
    let first = -8_334_601_228_800;
    for secs in [first, 0, last] {
        assert_eq!(from_epoch_secs(secs), Some(moment(secs, 0)), "{secs}");
    }
    for secs in [first - 1, last + 1, i64::MIN, i64::MAX] {
        assert_eq!(from_epoch_secs(secs), None, "{secs}");
    }
}

#[test]
fn a_date_key_prints_and_names_a_day() {
    for (key, shown, day) in [
        (20260211, "2026-02-11", Some(20495)),
        (20260101, "2026-01-01", Some(20454)),
        (20240229, "2024-02-29", Some(19782)),
        (20260229, "2026-02-29", None),
        (229, "0-02-29", Some(-719469)),
        (260101, "26-01-01", Some(-710031)),
        (123450101, "12345-01-01", Some(3789391)),
        (-10101, "-1--1--1", None),
    ] {
        assert_eq!(date_key_display(key), shown, "{key}");
        assert_eq!(date_key_day(key), day, "{key}");
    }
}

#[test]
fn rfc3339_text_names_its_utc_moment() {
    for (text, utc) in [
        ("2026-10-22T14:03:00.000Z", "2026-10-22T14:03:00+00:00"),
        ("2026-10-22T14:03:00+00:00", "2026-10-22T14:03:00+00:00"),
        ("2026-01-01T00:30:00+01:00", "2025-12-31T23:30:00+00:00"),
        ("2026-10-22T23:30:00-05:00", "2026-10-23T04:30:00+00:00"),
        ("2026-03-01t00:00:00z", "2026-03-01T00:00:00+00:00"),
        ("2026-03-01 00:00:00Z", "2026-03-01T00:00:00+00:00"),
        (
            "2026-03-01T01:00:00\u{2212}05:00",
            "2026-03-01T06:00:00+00:00",
        ),
        ("2026-07-01T00:00:00.5Z", "2026-07-01T00:00:00.500+00:00"),
        (
            "2026-07-01T00:00:00.123456789123Z",
            "2026-07-01T00:00:00.123456789+00:00",
        ),
        ("2026-01-01T00:00:00+23:59", "2025-12-31T00:01:00+00:00"),
        ("0000-01-01T00:00:00+00:01", "-0001-12-31T23:59:00+00:00"),
        ("9999-12-31T23:59:59-00:01", "+10000-01-01T00:00:59+00:00"),
    ] {
        assert_eq!(
            parse_rfc3339(text).map(rfc3339).as_deref(),
            Some(utc),
            "{text}"
        );
    }
}

#[test]
fn a_leap_second_stays_in_its_minute_and_day() {
    for text in ["2026-06-30T23:59:60Z", "2026-06-30T23:59:60.5+00:00"] {
        let t = parse_rfc3339(text).expect(text);
        assert_eq!(minute(t), "2026-06-30 23:59 UTC", "{text}");
        assert_eq!(date(t), "2026-06-30", "{text}");
        assert_eq!(epoch_secs(t), 1_782_863_999, "{text}");
    }
}

#[test]
fn text_outside_rfc3339_names_no_moment() {
    for text in [
        "",
        "yesterday",
        "2026-10-22",
        "2026-10-22T14:03:00",
        "2026-10-22T14:03Z",
        "2026-10-22T14:03:00+0000",
        "2026-10-22T14:03:00+00",
        "2026-10-22T14:03:00+00:0",
        "2026-10-22T14:03:00+00:001",
        "2026-10-22T14:03:00+24:00",
        "2026-10-22T14:03:00+00:60",
        "2026-10-22T14:03:00.Z",
        "2026-10-22T14:03:00Z ",
        " 2026-10-22T14:03:00Z",
        "2026-10-22X14:03:00Z",
        "2026-10-2\u{e9}14:03:00Z",
        "2026-10-22T14:03:0\u{e9}Z",
        "2026-02-29T00:00:00Z",
        "2026-13-01T00:00:00Z",
        "2026-00-01T00:00:00Z",
        "2026-10-00T00:00:00Z",
        "2026-10-22T24:00:00Z",
        "2026-10-22T14:60:00Z",
        "2026-10-22T14:03:61Z",
        "26-10-22T14:03:00Z",
        "+2026-10-22T14:03:00Z",
    ] {
        assert_eq!(parse_rfc3339(text), None, "{text:?}");
    }
}
