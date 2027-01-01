//! The checks behind `make gate`. Each one can go red, and has a test that makes it red.

pub mod answer;
pub mod answers;
pub mod attempt;
pub mod contracts;
pub mod demos;
pub mod falsifiers;
pub mod hooks;
pub mod hygiene;
pub mod map;
pub mod plan;
pub mod receipts;
pub mod record;
pub mod schema;
pub mod servers;
pub mod session;
pub mod settings;
pub mod shell;
pub mod steps;
pub mod talks;

use std::path::Path;

const USAGE: &str = "usage: check contracts | demos | hygiene | receipts <workflow> | map <map> <source> | plan <plan> <folder> \
    | answers <want> <got> \
    | hook <folder> <command> | try <settings> <command> \
    | tool <settings> <servers> <server/tool> \
    | session <record> <call>... | ended <answer> | answer <answer> <right> \
    | last <answer> <right> | talks <ids> <starts> \
    | rows <answer> <diary> | schema <schema> <right>";

/// A check of the whole repository.
fn whole(root: &Path, name: &str) -> Result<String, String> {
    match name {
        "contracts" => contracts::check(root, &shell::run),
        "demos" => demos::check(root),
        "hygiene" => hygiene::check(root),
        "help" => Ok(USAGE.to_string()),
        _ => Err(USAGE.to_string()),
    }
}

/// What one guard of a workspace says to a command.
fn guard(root: &Path, args: &[&str]) -> Result<String, String> {
    match args {
        ["hook", folder, line] => {
            hooks::ask(&root.join(folder), line).map(|said| hooks::text(&said))
        }
        ["try", settings, line] => attempt::check(root, settings, line),
        ["tool", settings, servers, target] => servers::check(root, settings, servers, target),
        ["session", record, calls @ ..] => session::check(root, record, calls),
        _ => print_mode(root, args),
    }
}

/// What one run without the interface left behind.
fn print_mode(root: &Path, args: &[&str]) -> Result<String, String> {
    match args {
        ["ended", file] => answer::ended(root, file),
        ["last", file, right] => answer::last(root, file, right),
        ["talks", ids, starts] => talks::check(root, ids, starts),
        _ => form(root, args),
    }
}

/// What an answer in JSON says, and the receipts, which are JSON too.
fn form(root: &Path, args: &[&str]) -> Result<String, String> {
    match args {
        ["answer", file, right] => answer::check(root, file, right),
        ["rows", file, diary] => answer::rows(root, file, diary),
        ["schema", file, right] => schema::check(root, file, right),
        ["receipts", workflow] => receipts::write(root, workflow, &shell::alone),
        _ => Err(USAGE.to_string()),
    }
}

/// Run the check that `args` names, in the repository at `root`. The text is what to print.
///
/// # Errors
/// The reason why the check is red.
pub fn run(root: &Path, args: &[&str]) -> Result<String, String> {
    match args {
        [name] => whole(root, name),
        ["map", map, source] => map::check(root, map, source),
        ["plan", plan, folder] => plan::check(root, plan, folder),
        ["answers", want, got] => answers::check(root, want, got),
        _ => guard(root, args),
    }
}
