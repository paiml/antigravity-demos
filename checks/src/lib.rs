//! The checks behind `make gate`. Each one can go red, and has a test that makes it red.

pub mod contracts;
pub mod demos;
pub mod falsifiers;
pub mod hygiene;
pub mod map;
pub mod plan;
pub mod shell;
pub mod steps;

use std::path::Path;

const USAGE: &str =
    "usage: check contracts | demos | hygiene | map <map> <source> | plan <plan> <folder>";

/// Run the check that `args` names, in the repository at `root`. The text is what to print.
///
/// # Errors
/// The reason why the check is red.
pub fn run(root: &Path, args: &[&str]) -> Result<String, String> {
    let check = match args {
        ["contracts"] => return contracts::check(root, &shell::run),
        ["map", map, source] => return map::check(root, map, source),
        ["plan", plan, folder] => return plan::check(root, plan, folder),
        ["demos"] => demos::check,
        ["hygiene"] => hygiene::check,
        ["help"] => return Ok(USAGE.to_string()),
        _ => return Err(USAGE.to_string()),
    };
    check(root)
}
