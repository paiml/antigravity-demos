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
fn one_weight_is_given_in_kilograms() {
    let kg = |weight, unit| work(1, 1, weight, unit).in_kg();
    assert!((kg(82.5, Unit::Kg) - 82.5).abs() < 1e-9);
    assert!((kg(100.0, Unit::Lb) - 45.359_237).abs() < 1e-9);
}

#[test]
fn both_units_stand_in_one_workout() {
    let (squat, row) = (work(5, 5, 82.5, Unit::Kg), work(3, 10, 100.0, Unit::Lb));
    is(&[squat, row], 3_423.277_11);
    is(&[row, squat], 3_423.277_11);
    is(&[], 0.0);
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
