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

#[test]
fn best_compares_in_kilos() {
    // 175 lb is the larger number, 82.5 kg is the heavier weight.
    assert_eq!(
        lines(&log().best()),
        [
            "2026-03-04;bench-press;3;8;135lb",
            "2026-03-08;row;4;10;50",
            "2026-03-05;squat;5;5;82.5"
        ]
    );
    let twice = Log::parse("2026-03-09;row;4;10;50\n2026-03-02;row;5;5;50\n").expect("a log");
    assert_eq!(lines(&twice.best()), ["2026-03-02;row;5;5;50"]);
}

#[test]
fn an_import_names_each_bad_line() {
    let mut log = Log::default();
    let import = log.import(
        "date,exercise,sets,weight\n\n2026-03-02,squat,5x5,80kg\n2026-02-30,row,4x10,50\n\
         2026-03-03,row,4x10,110lb\n2026-03-04,row\n",
    );
    assert_eq!(import.added, 2);
    assert_eq!(
        import.faults,
        [
            "line 4: bad date: 2026-02-30",
            "line 6: needs 4 fields: 2026-03-04,row"
        ]
    );
    assert_eq!(
        log.to_string(),
        "2026-03-02;squat;5;5;80\n2026-03-03;row;4;10;110lb\n"
    );
}

#[test]
fn a_purge_keeps_the_day_itself() {
    let mut log = log();
    assert_eq!(log.purge(date("2026-03-05")), (2, 3));
    assert_eq!(
        log.to_string(),
        "2026-03-05;squat;5;5;82.5\n2026-03-09;squat;5;5;175lb\n2026-03-08;row;4;10;50\n"
    );
}
