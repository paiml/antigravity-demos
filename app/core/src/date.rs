//! A calendar date, and the week it is in. This is the only place that knows where a week starts.

use std::fmt;
use std::str::FromStr;

/// A date from 1970 to 2099. Dates compare in calendar order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u32,
    month: u32,
    day: u32,
}

fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn days_in(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    fn next(self) -> Self {
        let Self { year, month, day } = self;
        if day < days_in(year, month) {
            Self {
                day: day + 1,
                ..self
            }
        } else if month < 12 {
            Self {
                year,
                month: month + 1,
                day: 1,
            }
        } else {
            Self {
                year: year + 1,
                month: 1,
                day: 1,
            }
        }
    }

    fn previous(self) -> Self {
        let Self { year, month, day } = self;
        if day > 1 {
            Self {
                day: day - 1,
                ..self
            }
        } else if month > 1 {
            Self {
                year,
                month: month - 1,
                day: days_in(year, month - 1),
            }
        } else {
            Self {
                year: year - 1,
                month: 12,
                day: 31,
            }
        }
    }

    /// Days since Monday: 0 for a Monday, 6 for a Sunday.
    fn weekday(self) -> u32 {
        // January and February count as months 13 and 14 of the year before (Zeller).
        let (year, month) = match self.month {
            1 | 2 => (self.year - 1, self.month + 12),
            month => (self.year, month),
        };
        let leap_days = year / 4 - year / 100 + year / 400;
        (self.day + 13 * (month + 1) / 5 + year + leap_days + 5) % 7
    }

    /// The Monday of this week.
    #[must_use]
    pub fn monday(self) -> Self {
        (0..self.weekday()).fold(self, |date, _| date.previous())
    }

    /// The Sunday of this week.
    #[must_use]
    pub fn sunday(self) -> Self {
        (self.weekday()..6).fold(self, |date, _| date.next())
    }
}

impl FromStr for Date {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let bad = || format!("bad date: {text}");
        let shape = |(i, b): (usize, u8)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        };
        if text.len() != 10 || !text.bytes().enumerate().all(shape) {
            return Err(bad());
        }
        // The shape is right, so each of these is a digit.
        let digits = |n: u32, b: &u8| n * 10 + u32::from(b - b'0');
        let number = |from: usize, to: usize| text.as_bytes()[from..to].iter().fold(0, digits);
        let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
        let real = (1970..=2099).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in(year, month)).contains(&day);
        if real {
            Ok(Self { year, month, day })
        } else {
            Err(bad())
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}
