//! The whole log, and the questions one can ask it.

use crate::{Date, Session};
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
}

/// The data file.
impl fmt::Display for Log {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|session| writeln!(f, "{session}"))
    }
}
