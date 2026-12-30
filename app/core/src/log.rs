//! The whole log, and the questions one can ask it.

use crate::{Date, Session};
use std::collections::BTreeMap;
use std::fmt;

/// Sessions in the order they were logged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Log(Vec<Session>);

/// The sessions from a Monday to a Sunday.
#[derive(Debug, PartialEq)]
pub struct Week<'a> {
    pub from: Date,
    pub to: Date,
    pub sessions: Vec<&'a Session>,
    pub total_kg: f64,
}

/// What came of an import: how many sessions were added, and what is wrong with each other line.
#[derive(Debug, PartialEq)]
pub struct Import {
    pub added: usize,
    pub faults: Vec<String>,
}

impl Log {
    /// Read the data file.
    ///
    /// # Errors
    /// Names the first line that is broken. A broken log is never read in part.
    pub fn parse(text: &str) -> Result<Self, String> {
        let read =
            |(i, line)| Session::from_line(line).map_err(|_| format!("line {} is broken", i + 1));
        text.lines()
            .enumerate()
            .map(read)
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn add(&mut self, session: Session) {
        self.0.push(session);
    }

    fn by_date(&self) -> Vec<&Session> {
        let mut sessions: Vec<_> = self.0.iter().collect();
        sessions.sort_by_key(|session| session.date);
        sessions
    }

    /// Every session of one exercise, oldest first.
    #[must_use]
    pub fn history(&self, exercise: &str) -> Vec<&Session> {
        let mut sessions = self.by_date();
        sessions.retain(|session| session.exercise == exercise);
        sessions
    }

    /// The week that `date` is in.
    #[must_use]
    pub fn week(&self, date: Date) -> Week<'_> {
        let (from, to) = (date.monday(), date.sunday());
        let mut sessions = self.by_date();
        sessions.retain(|session| (from..=to).contains(&session.date));
        let moved = sessions.iter().map(|session| session.moved_kg());
        let total_kg = 0.0 + moved.sum::<f64>(); // the sum of nothing is -0.0
        Week {
            from,
            to,
            sessions,
            total_kg,
        }
    }

    /// The heaviest session of each exercise, a to z. Of two that are equal, the older one.
    #[must_use]
    pub fn best(&self) -> Vec<&Session> {
        let mut best: BTreeMap<&str, &Session> = BTreeMap::new();
        for session in self.by_date() {
            let top = best.entry(&session.exercise).or_insert(session);
            if session.weight.in_kg() > top.weight.in_kg() {
                *top = session;
            }
        }
        best.into_values().collect()
    }

    /// Add each good line of `date,exercise,sets,weight`; name each bad one.
    pub fn import(&mut self, text: &str) -> Import {
        let (before, mut faults) = (self.0.len(), Vec::new());
        for (i, line) in text.lines().enumerate() {
            if line.is_empty() || line == "date,exercise,sets,weight" {
                continue;
            }
            match Session::from_row(line) {
                Ok(session) => self.add(session),
                Err(fault) => faults.push(format!("line {}: {fault}", i + 1)),
            }
        }
        Import {
            added: self.0.len() - before,
            faults,
        }
    }

    /// Delete every session before `date`. Gives how many were deleted and how many are left.
    pub fn purge(&mut self, date: Date) -> (usize, usize) {
        let before = self.0.len();
        self.0.retain(|session| session.date >= date);
        (before - self.0.len(), self.0.len())
    }
}

/// The data file.
impl fmt::Display for Log {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|session| writeln!(f, "{session}"))
    }
}
