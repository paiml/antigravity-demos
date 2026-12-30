//! One command line, run the way a person types it.

use std::path::Path;
use std::process::Command;

/// What a command printed, both streams in the order they came, and its exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Ran {
    pub code: i32,
    pub text: String,
}

/// Anything that can run a command line in a folder. Tests bring their own.
pub type Runner<'a> = &'a dyn Fn(&Path, &str) -> Result<Ran, String>;

/// Run `line` with `sh` in `dir`.
///
/// # Errors
/// When the shell does not start, or when a signal ends it.
pub fn run(dir: &Path, line: &str) -> Result<Ran, String> {
    let line = format!("exec 2>&1\n{line}");
    collect(Command::new("sh").args(["-c", &line]).current_dir(dir))
}

/// Run a command to its end and keep what it wrote to standard output.
///
/// # Errors
/// When it does not start, or when a signal ends it.
pub fn collect(command: &mut Command) -> Result<Ran, String> {
    let output = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    let code = output
        .status
        .code()
        .ok_or_else(|| format!("a signal ended: {command:?}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok(Ran { code, text })
}
