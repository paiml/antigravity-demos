//! How much was moved in a workout, in kilograms.

const KG_PER_LB: f64 = 0.453_592_37;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Kg,
    Lb,
}

/// One exercise: sets, reps and the weight in its own unit.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub sets: u32,
    pub reps: u32,
    pub weight: f64,
    pub unit: Unit,
}

impl Work {
    /// The weight in kilograms.
    #[must_use]
    pub fn in_kg(&self) -> f64 {
        match self.unit {
            Unit::Kg => self.weight,
            Unit::Lb => self.weight * KG_PER_LB,
        }
    }
}

/// Sets x reps x weight, all of it added up.
#[must_use]
pub fn total_kg(work: &[Work]) -> f64 {
    work.iter()
        .map(|w| f64::from(w.sets) * f64::from(w.reps) * w.in_kg())
        .sum()
}
