//! The parts of a session.

use workout_core::{Session, exercise, sets};

#[test]
fn a_session_names_its_first_bad_part() {
    assert_eq!(exercise("bench-press-2").as_deref(), Ok("bench-press-2"));
    assert_eq!(sets("3x12"), Ok((3, 12)));
    for bad in ["", "5", "x5", "0x5", "5x100", "5x5x5"] {
        assert_eq!(sets(bad), Err(format!("bad sets: {bad}")));
    }
    let new = |date, name, work, weight: &str| {
        Session::new(date, name, work, weight.parse()).map(|s| s.to_string())
    };
    assert_eq!(
        new("2026-03-02", "row", "4x10", "50kg").as_deref(),
        Ok("2026-03-02;row;4;10;50")
    );
    assert_eq!(new("x", "Row", "4", "0"), Err("bad date: x".to_string()));
    assert_eq!(
        new("2026-03-02", "Row", "4", "0"),
        Err("bad exercise: Row".to_string())
    );
    assert_eq!(
        new("2026-03-02", "row", "4", "0"),
        Err("bad sets: 4".to_string())
    );
    assert_eq!(
        new("2026-03-02", "row", "4x10", "0"),
        Err("bad weight: 0".to_string())
    );
}
