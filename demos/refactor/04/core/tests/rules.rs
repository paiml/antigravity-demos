//! The rules, asked directly: no program is started and no text is read.

use workout_core::{Session, Unit, Weight, best, is_date, monday, week};

fn session(date: &str, exercise: &str, number: f64, unit: Unit) -> Session {
    Session {
        date: date.to_string(),
        exercise: exercise.to_string(),
        sets: 5,
        reps: 5,
        weight: Weight { number, unit },
    }
}

#[test]
fn a_date_is_a_day_that_exists() {
    for good in ["1970-01-01", "2028-02-29", "2099-12-31"] {
        assert!(is_date(good), "{good}");
    }
    for bad in ["", "today", "2026-02-29", "2026-04-31", "1969-12-31"] {
        assert!(!is_date(bad), "{bad}");
    }
}

#[test]
fn a_week_starts_on_monday() {
    for (date, first) in [
        ("1970-01-01", "1969-12-29"),
        ("2024-03-01", "2024-02-26"),
        ("2026-03-02", "2026-03-02"),
        ("2026-03-08", "2026-03-02"),
    ] {
        assert_eq!(monday(date), first, "{date}");
    }
}

#[test]
fn a_week_ends_on_sunday() {
    let log = [
        session("2026-03-09", "row", 50.0, Unit::Kg),
        session("2026-03-08", "row", 50.0, Unit::Kg),
        session("2026-03-02", "squat", 80.0, Unit::Kg),
        session("2026-03-01", "squat", 80.0, Unit::Kg),
    ];
    let found = week(&log, "2026-03-04");
    assert_eq!(found.from, "2026-03-02");
    assert_eq!(found.to, "2026-03-08");
    assert_eq!(found.sessions, [log[2].clone(), log[1].clone()]);
    assert_eq!(found.total_kg, 3250.0);
}

#[test]
fn the_older_of_two_equal_bests_wins() {
    let log = [
        session("2026-03-05", "squat", 80.0, Unit::Kg),
        session("2026-03-02", "squat", 80.0, Unit::Kg),
        session("2026-03-09", "squat", 175.0, Unit::Lb),
        session("2026-03-04", "row", 50.0, Unit::Kg),
    ];
    assert_eq!(best(&log), [log[3].clone(), log[1].clone()]);
}
