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
        ("", "premature end of input"),
        ("not-a-date", "input contains invalid characters"),
        ("02/01/2026", "input contains invalid characters"),
        ("+ 2026-01-01", "input contains invalid characters"),
        ("12026-01-01", "input contains invalid characters"),
        ("+99999999999999999999-01-01", "input is out of range"),
        ("+3000000000-01-01", "input is out of range"),
        ("+262143-01-01", "input is out of range"),
        ("-262144-01-01", "input is out of range"),
        ("2026", "premature end of input"),
        ("2026 -01-01", "input contains invalid characters"),
        ("2026-", "premature end of input"),
        ("2026-13-01", "input is out of range"),
        ("2026-00-01", "input is out of range"),
        ("2026-xx-01", "input contains invalid characters"),
        ("2026-02", "premature end of input"),
        ("2026-001-01", "input is out of range"),
        ("2026-02-", "premature end of input"),
        ("2026-01-00", "input is out of range"),
        ("2026-01-32", "input is out of range"),
        ("2026-01-001", "input is out of range"),
        ("2026-01-011", "trailing input"),
        ("2026-01-01x", "trailing input"),
        ("2026-01-01 ", "trailing input"),
        ("2026-02-29", "input is out of range"),
        ("2026-04-31", "input is out of range"),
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
