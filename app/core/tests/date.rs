//! A real date, and its week.

use workout_core::Date;

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

#[test]
fn a_week_runs_from_monday_to_sunday() {
    for (day, monday, sunday) in [
        ("1970-01-01", "1969-12-29", "1970-01-04"),
        ("2024-02-29", "2024-02-26", "2024-03-03"),
        ("2024-12-31", "2024-12-30", "2025-01-05"),
        ("2025-03-02", "2025-02-24", "2025-03-02"),
        ("2026-04-27", "2026-04-27", "2026-05-03"),
    ] {
        assert_eq!(date(day).monday().to_string(), monday, "{day}");
        assert_eq!(date(day).sunday().to_string(), sunday, "{day}");
    }
}

#[test]
fn only_a_real_date_is_a_date() {
    for good in ["1970-01-01", "2000-02-29", "2028-02-29", "2099-12-31"] {
        assert_eq!(date(good).to_string(), good);
    }
    for bad in [
        "",
        "today",
        "2026-3-02",
        "2026/03/02",
        "2026-03-0x",
        "1969-12-31",
        "2100-01-01",
        "2026-00-10",
        "2026-13-10",
        "2026-01-00",
        "2026-01-32",
        "2026-04-31",
        "2026-02-29",
        "2026-03-é",
    ] {
        assert_eq!(bad.parse::<Date>(), Err(format!("bad date: {bad}")));
    }
}
