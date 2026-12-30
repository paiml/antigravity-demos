//! Every demo is typed again, in a clean copy of the repository, and must print its `commands.out`.

use crate::shell::{collect, run};
use crate::steps::{self, Environment, Step};
use std::env::var_os;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The names of the folders in `dir`, sorted. A file or a link beside them is an error, not skipped,
/// and so is a name with other signs than letters and digits, or no folder at all.
fn folders(dir: &Path) -> Result<Vec<String>, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let plain = name.chars().all(|c| c.is_ascii_alphanumeric());
        if !plain || !entry.file_type().map_err(failed)?.is_dir() {
            return Err(format!(
                "{}: not a folder of a demo",
                entry.path().display()
            ));
        }
        found.push(name);
    }
    if found.is_empty() {
        return Err(format!("{}: no demo", dir.display()));
    }
    found.sort();
    Ok(found)
}

/// A copy of all that git has staged or committed. What is only on this disk is not in it. The copy
/// is a repository of its own, with all of it staged, so a step that calls git does not reach this one.
fn copy(root: &Path, name: &str) -> Result<PathBuf, String> {
    let to = root.join("target/demos").join(name);
    if to.exists() {
        fs::remove_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    let prefix = format!("--prefix=target/demos/{name}/");
    let words: [(&Path, &[&str]); 3] = [
        (root, &["git", "checkout-index", "--all", &prefix]),
        (&to, &["git", "init", "-q"]),
        (&to, &["git", "add", "--all", "--force"]),
    ];
    for (dir, words) in words {
        let ran = run(dir, words)?;
        if ran.code != 0 {
            return Err(ran.text);
        }
    }
    Ok(to)
}

/// What a step sees of the outside: where the programs are, and where temporary files go. The rest is in `steps.toml`.
fn outside() -> impl Iterator<Item = (&'static str, OsString)> {
    let names = ["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "TMPDIR"];
    names.into_iter().filter_map(|n| Some((n, var_os(n)?)))
}

/// Type one step. A step that takes too long ends with code 124.
fn step(copy: &Path, place: &Environment, step: &Step) -> Result<String, String> {
    let mut command = Command::new("timeout");
    command
        .arg(step.timeout_s.to_string())
        .args(["sh", "-c", &format!("exec 2>&1\n{}", step.line)])
        .env_clear()
        .envs(outside())
        .envs(&place.env)
        .current_dir(copy.join(&place.workdir));
    let ran = collect(command)?;
    if ran.code != step.exit {
        return Err(format!("step {}: exit {}\n{}", step.id, ran.code, ran.text));
    }
    let end = if ran.text.is_empty() || ran.text.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    Ok(format!(
        "$ {}\n{}{end}[exit {}]\n",
        step.line, ran.text, ran.code
    ))
}

/// Type one demo and compare, all of it from the copy. What it printed stays in
/// `target/demos/<name>.out`.
fn judge(root: &Path, dir: &str, name: &str) -> Result<(), String> {
    let copy = copy(root, name)?;
    let read = |file: &str| {
        let path = copy.join(dir).join(file);
        fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))
    };
    let demo = steps::read(&read("steps.toml")?, name)?;
    let right = read("commands.out"); // before a step can write it
    let typed = |s| step(&copy, &demo.environment, s);
    let seen = demo
        .steps
        .iter()
        .map(typed)
        .collect::<Result<String, _>>()?;
    let kept = copy.with_extension("out");
    fs::write(&kept, &seen).map_err(|e| format!("{}: {e}", kept.display()))?;
    if seen != right? {
        return Err(format!(
            "commands.out is not what it prints: {}",
            kept.display()
        ));
    }
    Ok(())
}

/// Type every demo in `demos/<part>/<number>/` of one part. The number is how many there are.
fn typed(root: &Path, part: &str) -> Result<usize, String> {
    let numbers = folders(&root.join("demos").join(part))?;
    for number in &numbers {
        let name = format!("{part}-{number}");
        judge(root, &format!("demos/{part}/{number}"), &name)
            .map_err(|reason| format!("{name}: {reason}"))?;
    }
    Ok(numbers.len())
}

/// Type every demo of `part`.
///
/// # Errors
/// No demo, a stray file, a step with another exit code, or other output than `commands.out`.
pub fn part(root: &Path, part: &str) -> Result<String, String> {
    typed(root, part).map(|count| format!("ok {count} demos"))
}

/// Type every demo of every part.
///
/// # Errors
/// As for one part.
pub fn check(root: &Path) -> Result<String, String> {
    let mut count = 0;
    for part in folders(&root.join("demos"))? {
        count += typed(root, &part)?;
    }
    Ok(format!("ok {count} demos"))
}
