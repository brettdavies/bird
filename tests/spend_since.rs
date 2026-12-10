//! Which dates `bird spend --since` accepts, and what it says about the rest.

mod common;

/// `bird --no-cache spend --since=<date>`, whose `since` field shows the date
/// bird read rather than the text it was given.
fn spend_since(date: &str) -> (u8, String, String) {
    let env = common::TestEnv::new();
    let since = format!("--since={date}");
    common::run_in_process(
        &["bird", "--output", "json", "--no-cache", "spend", &since],
        &env,
    )
}

#[test]
fn since_accepts_these_dates() {
    for (date, read_as) in [
        ("2026-02-01", "2026-02-01"),
        ("2024-02-29", "2024-02-29"),
        ("2026-2-1", "2026-02-01"),
        ("26-2-1", "26-02-01"),
        ("0000-02-29", "0-02-29"),
        (" 2026-02-01", "2026-02-01"),
        ("2026- 02- 01", "2026-02-01"),
        ("\t2026-\n2-\u{a0}1", "2026-02-01"),
        ("+2026-02-01", "2026-02-01"),
        ("+0000002026-02-01", "2026-02-01"),
        ("+12026-01-01", "12026-01-01"),
        ("-0000-01-01", "0-01-01"),
        ("-0001-01-01", "-1--1--1"),
        ("+262142-12-31", "262142-12-31"),
        ("-262143-01-01", "-262143--1--1"),
    ] {
        let (exit, stdout, stderr) = spend_since(date);
        assert_eq!(exit, 0, "{date:?}: {stderr}");
        let doc: serde_json::Value = serde_json::from_str(stdout.trim()).expect("test: json");
        assert_eq!(doc["since"], read_as, "{date:?}");
    }
}

#[test]
fn since_refuses_these_dates() {
    for (date, reason) in [
        ("", "year must be a number"),
        ("not-a-date", "year must be a number"),
        ("+ 2026-01-01", "year must be a number"),
        ("12026-01-01", "year has more than four digits"),
        ("20260101", "year, month, and day must be separated by '-'"),
        (
            "12345/01/01",
            "year, month, and day must be separated by '-'",
        ),
        (
            "+99999999999999999999-01-01",
            "year must be from -262143 to 262142",
        ),
        ("+3000000000-01-01", "year must be from -262143 to 262142"),
        ("+262143-01-01", "year must be from -262143 to 262142"),
        ("-262144-01-01", "year must be from -262143 to 262142"),
        ("02/01/2026", "year must be followed by '-'"),
        ("2026/01/01", "year must be followed by '-'"),
        ("2026 -01-01", "year must be followed by '-'"),
        ("2026", "month is missing"),
        ("2026-", "month is missing"),
        ("2026-13-01", "month must be 01-12"),
        ("2026-00-01", "month must be 01-12"),
        ("2026-xx-01", "month must be 01-12"),
        ("2026-001-01", "month has more than two digits"),
        ("2026-0101", "month has more than two digits"),
        ("2026-02/01", "month must be followed by '-'"),
        ("2026-02", "day is missing"),
        ("2026-02-", "day is missing"),
        ("2026-01-00", "day must be 01-31"),
        ("2026-01-32", "day must be 01-31"),
        ("2026-01-001", "day has more than two digits"),
        ("2026-01-011", "day has more than two digits"),
        ("2026-01-01x", "unexpected text after the day"),
        ("2026-01-01 ", "unexpected text after the day"),
        ("2026-02-29", "that month has 28 days"),
        ("2024-02-30", "that month has 29 days"),
        ("1900-02-29", "that month has 28 days"),
        ("2026-04-31", "that month has 30 days"),
    ] {
        let (exit, stdout, stderr) = spend_since(date);
        assert_eq!(exit, 1, "{date:?}: {stdout}");
        let doc: serde_json::Value = serde_json::from_str(stderr.trim()).expect("test: json");
        assert_eq!(doc["reason"], "validation", "{date:?}");
        assert_eq!(
            doc["message"],
            format!("invalid date '{date}': {reason} (expected YYYY-MM-DD)"),
            "{date:?}"
        );
    }
}
