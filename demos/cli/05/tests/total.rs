//! These tests decide. One pound is 0.45359237 kg.
use total::{Unit, Work, total_kg};

fn work(sets: u32, reps: u32, weight: f64, unit: Unit) -> Work {
    Work {
        sets,
        reps,
        weight,
        unit,
    }
}

fn is(work: &[Work], right: f64) {
    let total = total_kg(work);
    assert!((total - right).abs() < 1e-6, "{total}, not {right}");
}

#[test]
fn kilograms_are_added_up() {
    is(
        &[work(5, 5, 82.5, Unit::Kg), work(3, 5, 110.0, Unit::Kg)],
        3712.5,
    );
}

#[test]
fn pounds_are_not_kilograms() {
    is(&[work(3, 10, 100.0, Unit::Lb)], 1_360.777_11);
}
