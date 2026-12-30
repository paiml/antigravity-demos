//! Kilos and pounds.

use workout_core::{Unit, Weight};

#[test]
fn a_pound_is_not_a_kilo() {
    let pounds: Weight = "100lb".parse().expect("pounds");
    assert_eq!((pounds.value(), pounds.unit()), (100.0, Unit::Lb));
    assert!((pounds.in_kg() - 45.359_237).abs() < 1e-9);
    assert_eq!(pounds.to_string(), "100 lb");
    for kilos in ["82.5", "82.5kg"] {
        let kilos: Weight = kilos.parse().expect("kilos");
        assert!((kilos.in_kg() - 82.5).abs() < 1e-9);
        assert_eq!(kilos.to_string(), "82.5 kg");
    }
    for bad in ["", "0", "-5", "1000", "NaN", "inf", "heavy", "0lb"] {
        assert_eq!(bad.parse::<Weight>(), Err(format!("bad weight: {bad}")));
    }
}
