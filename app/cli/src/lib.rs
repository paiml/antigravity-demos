//! The commands: read the words and the data file, ask `workout-core`, print the answer.

pub mod args;

/// Why a command did not work. Code 1 is a problem with the data, code 2 with the command line.
#[derive(Debug, PartialEq)]
pub struct Fault {
    pub code: u8,
    pub text: String,
}

impl Fault {
    fn usage(text: impl Into<String>) -> Self {
        Self {
            code: 2,
            text: text.into() + "\n",
        }
    }
}
