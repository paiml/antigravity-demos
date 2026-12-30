//! The checks behind `make gate`. Each one can go red, and has a test that makes it red.

pub mod falsifiers;
pub mod shell;

const USAGE: &str = "usage: check help";

/// Run the check that `args` names. The text is what to print.
///
/// # Errors
/// The reason why the check is red.
pub fn run(args: &[&str]) -> Result<String, String> {
    match args {
        ["help"] => Ok(USAGE.to_string()),
        _ => Err(USAGE.to_string()),
    }
}
