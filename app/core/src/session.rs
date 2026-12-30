//! One line of the log: an exercise done on one day.

use crate::{Date, Unit, Weight};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub date: Date,
    pub exercise: String,
    pub sets: u32,
    pub reps: u32,
    pub weight: Weight,
}

/// The name of an exercise: small letters, digits and `-`.
///
/// # Errors
/// Empty, or any other character.
pub fn exercise(text: &str) -> Result<String, String> {
    let fits = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if text.is_empty() || !text.chars().all(fits) {
        return Err(format!("bad exercise: {text}"));
    }
    Ok(text.to_string())
}

/// Sets and reps, as in `5x5`.
///
/// # Errors
/// Not two numbers from 1 to 99.
pub fn sets(text: &str) -> Result<(u32, u32), String> {
    let number = |part: &str| part.parse().ok().filter(|n| (1..=99).contains(n));
    text.split_once('x')
        .and_then(|(sets, reps)| Some((number(sets)?, number(reps)?)))
        .ok_or_else(|| format!("bad sets: {text}"))
}

impl Session {
    /// Read a line of the data file: `2026-03-02;squat;5;5;80`, with `lb` behind pounds.
    pub(crate) fn from_line(line: &str) -> Result<Self, String> {
        let fields: Vec<&str> = line.split(';').collect();
        let [date, name, set, rep, weight] = fields[..] else {
            return Err(format!("needs 5 fields: {line}"));
        };
        Self::new(date, name, &format!("{set}x{rep}"), weight.parse())
    }

    /// Read a line of a file to import: `2026-03-02,squat,5x5,80kg`.
    pub(crate) fn from_row(line: &str) -> Result<Self, String> {
        let fields: Vec<&str> = line.split(',').collect();
        let [date, name, work, weight] = fields[..] else {
            return Err(format!("needs 4 fields: {line}"));
        };
        Self::new(date, name, work, weight.parse())
    }

    /// Put a session together from text, and check each part.
    ///
    /// # Errors
    /// Names the first part that is wrong.
    pub fn new(
        date: &str,
        name: &str,
        work: &str,
        weight: Result<Weight, String>,
    ) -> Result<Self, String> {
        let date = date.parse()?;
        let exercise = exercise(name)?;
        let (sets, reps) = sets(work)?;
        Ok(Self {
            date,
            exercise,
            sets,
            reps,
            weight: weight?,
        })
    }

    /// The weight moved: sets times reps times weight, in kilograms.
    #[must_use]
    pub fn moved_kg(&self) -> f64 {
        f64::from(self.sets * self.reps) * self.weight.in_kg()
    }
}

/// The line in the data file.
impl fmt::Display for Session {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Self {
            date,
            exercise,
            sets,
            reps,
            weight,
        } = self;
        let mark = if weight.unit() == Unit::Lb { "lb" } else { "" };
        write!(
            f,
            "{date};{exercise};{sets};{reps};{}{mark}",
            weight.value()
        )
    }
}
