//! The rules of the training log. Nothing here prints, opens a file or asks for today's date.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    Kg,
    Lb,
}

/// A weight in the unit in which it was logged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weight {
    pub number: f64,
    pub unit: Unit,
}

/// One entry of the log. The date is written like 2026-03-02.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub date: String,
    pub exercise: String,
    pub sets: i32,
    pub reps: i32,
    pub weight: Weight,
}

/// The sessions from a Monday to a Sunday, in the order of their dates.
#[derive(Clone, Debug, PartialEq)]
pub struct Week {
    pub from: String,
    pub to: String,
    pub sessions: Vec<Session>,
    pub total_kg: f64,
}

/// Whether `text` is a day that the log accepts.
pub fn is_date(text: &str) -> bool {
    todo!()
}

/// The Monday of the week that `date` is in.
pub fn monday(date: &str) -> String {
    todo!()
}

/// The week that `date` is in.
pub fn week(sessions: &[Session], date: &str) -> Week {
    todo!()
}

/// The best session of each exercise, a to z.
pub fn best(sessions: &[Session]) -> Vec<Session> {
    todo!()
}
