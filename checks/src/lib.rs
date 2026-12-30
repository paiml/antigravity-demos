//! The checks behind `make gate`. Each one can go red, and has a test that makes it red.

pub mod falsifiers;
pub mod shell;

use std::path::Path;

const USAGE: &str = "usage: check help";

/// Run the check that `args` names, in the repository at `root`. The text is what to print.
///
/// # Errors
/// The reason why the check is red.
pub fn run(_root: &Path, args: &[&str]) -> Result<String, String> {
    match args {
        ["help"] => Ok(USAGE.to_string()),
        _ => Err(USAGE.to_string()),
    }
}
