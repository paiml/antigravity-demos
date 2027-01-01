//! One command, given as words. No shell stands between, so a word is never more than a word.

use std::env::var_os;
use std::ffi::OsString;
use std::io::{Read, pipe};
use std::path::Path;
use std::process::{Command, Stdio};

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
}

/// What a program sees of the outside: where the programs are.
pub fn outside() -> impl Iterator<Item = (&'static str, OsString)> {
    let names = ["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"];
    names.into_iter().filter_map(|n| Some((n, var_os(n)?)))
}

/// The same as `run`, but the program sees only the outside. A caller can name another repository
/// to git, another folder to cargo, or tell make to go on after a fault; none of it comes through.
/// A commit that git was told to show in place of another is not shown.
///
/// # Errors
/// As for `run`.
pub fn alone(dir: &Path, words: &[&str]) -> Result<Ran, String> {
    let (program, rest) = words.split_first().ok_or("no command")?;
    let mut command = Command::new(program);
    command.args(rest).current_dir(dir);
    command.env_clear().envs(outside());
    command.envs(var_os("TMPDIR").map(|to| ("TMPDIR", to)));
    command.env("GIT_NO_REPLACE_OBJECTS", "1");
    collect(command)
}

/// Run a command to its end. Both streams go into one pipe, so they keep their order.
///
/// # Errors
/// When it does not start, or when a signal ends it.
pub fn collect(mut command: Command) -> Result<Ran, String> {
    let name = format!("{command:?}");
    let mut both = || {
        let (mut reader, writer) = pipe()?;
        let child = command.stdout(writer.try_clone()?).stderr(writer).spawn();
        command.stdout(Stdio::null()).stderr(Stdio::null()); // it held our ends of the pipe
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        Ok((child?.wait()?, bytes))
    };
    let (status, bytes) = both().map_err(|e: std::io::Error| format!("{name}: {e}"))?;
    let code = status
        .code()
        .ok_or_else(|| format!("a signal ended: {name}"))?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(Ran { code, text })
}
