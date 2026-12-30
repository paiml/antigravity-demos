//! The checks behind `make gate`. Each one can go red, and has a test that makes it red.

pub mod contracts;
pub mod demos;
pub mod falsifiers;
pub mod hygiene;
pub mod map;
pub mod shell;
pub mod steps;

use std::path::Path;

const USAGE: &str = "usage: check contracts | demos | hygiene | map <map> <source>";

/// Run the check that `args` names, in the repository at `root`. The text is what to print.
///
/// # Errors
/// The reason why the check is red.
pub fn run(root: &Path, args: &[&str]) -> Result<String, String> {
    match args {
        ["contracts"] => contracts::check(root, &shell::run),
        ["demos"] => demos::check(root),
        ["map", map, source] => map::check(root, map, source),
        ["hygiene"] => hygiene::check(root),
        ["help"] => Ok(USAGE.to_string()),
        _ => Err(USAGE.to_string()),
    }
}
