//! One command, given as words. No shell stands between, so a word is never more than a word.

use std::io::{Read, pipe};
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

/// Run `words` in `dir`: the program, then its arguments.
///
/// # Errors
/// No words, a program that does not start, or a signal that ends it.
pub fn run(dir: &Path, words: &[&str]) -> Result<Ran, String> {
    let (program, rest) = words.split_first().ok_or("no command")?;
    let mut command = Command::new(program);
    command.args(rest).current_dir(dir);
    collect(command)
        .map_err(|e| format!("{words:?}: {e}"))?
        .ok_or_else(|| format!("a signal ended: {words:?}"))
}

/// Both streams go into one pipe. It ends when the command and its last writer are gone.
fn collect(mut command: Command) -> std::io::Result<Option<Ran>> {
    let (mut reader, writer) = pipe()?;
    let mut child = command.stdout(writer.try_clone()?).stderr(writer).spawn()?;
    drop(command); // it holds our ends of the pipe
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(child.wait()?.code().map(|code| Ran { code, text }))
}
