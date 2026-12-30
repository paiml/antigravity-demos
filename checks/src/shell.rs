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
    let output = Command::new("sh")
        .args(["-c", &format!("exec 2>&1\n{line}")])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("sh in {}: {e}", dir.display()))?;
    let code = output
        .status
        .code()
        .ok_or_else(|| format!("a signal ended: {line}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok(Ran { code, text })
}
