//! One command, given as words, so that no shell reads a word as more than a word.

use std::path::Path;
use std::process::Command;

/// What a command printed, both streams in the order they came, and its exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Ran {
    pub code: i32,
    pub text: String,
}

/// Anything that can run a command in a folder. Tests bring their own.
pub type Runner<'a> = &'a dyn Fn(&Path, &[&str]) -> Result<Ran, String>;

/// Run `words` in `dir`. The shell only joins the two streams.
///
/// # Errors
/// When the shell does not start, or when a signal ends the command.
pub fn run(dir: &Path, words: &[&str]) -> Result<Ran, String> {
    let mut shell = Command::new("sh");
    shell.args(["-c", "exec \"$@\" 2>&1", "sh"]).args(words);
    collect(shell.current_dir(dir))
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
