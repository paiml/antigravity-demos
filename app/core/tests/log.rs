//! The questions one can ask the log.

use workout_core::{Date, Log, Session};

const LOG: &str = "\
2026-03-05;squat;5;5;82.5
2026-03-02;squat;5;5;80
2026-03-04;bench-press;3;8;135lb
2026-03-09;squat;5;5;175lb
2026-03-08;row;4;10;50
";

fn log() -> Log {
    Log::parse(LOG).expect("a log")
}

fn date(text: &str) -> Date {
    text.parse().expect("a date")
}

fn lines(sessions: &[&Session]) -> Vec<String> {
    sessions.iter().map(ToString::to_string).collect()
}

#[test]
fn the_file_comes_back_as_it_was() {
    assert_eq!(log().to_string(), LOG);
    assert_eq!(Log::parse(""), Ok(Log::default()));
    for broken in [
        "2026-03-02;squat",
        "2026-03-02;squat;5;5;x",
        "2026-03-02;squat;5;5;80;1",
    ] {
        let text = format!("{LOG}{broken}\n");
        assert_eq!(Log::parse(&text), Err("line 6 is broken".to_string()));
    }
}

#[test]
fn history_is_one_exercise_oldest_first() {
    assert_eq!(
        lines(&log().history("squat")),
        [
            "2026-03-02;squat;5;5;80",
            "2026-03-05;squat;5;5;82.5",
            "2026-03-09;squat;5;5;175lb"
        ]
    );
    assert!(log().history("curl").is_empty());
}

#[test]
fn a_week_adds_up_in_kilos() {
    let log = log();
    let week = log.week(date("2026-03-04"));
    assert_eq!(
        (week.from, week.to),
        (date("2026-03-02"), date("2026-03-08"))
    );
    assert_eq!(week.sessions.len(), 4);
    // 2000 + 3 x 8 x 135 lb + 2062.5 + 2000
    assert!(
        (week.total_kg - 7_532.139_278_8).abs() < 1e-6,
        "{}",
        week.total_kg
    );
}

#[test]
fn a_week_without_sessions_adds_up_to_zero() {
    let total = log().week(date("2020-01-01")).total_kg;
    assert_eq!(
        format!("{total:.1}"),
        "0.0",
        "a sum of nothing is minus zero"
    );
}
