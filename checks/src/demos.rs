//! Every demo is typed again, in a clean copy of the repository, and must print its `commands.out`.

use crate::shell::{Ran, alone, collect, outside, run};
use crate::steps::{self, Environment, Step};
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

/// Run git in the copy, which is a repository of its own.
fn own(dir: &Path, words: &[&str]) -> Result<Ran, String> {
    alone(dir, &[&["git"], words].concat())
}

/// A copy of all that git has staged or committed. What is only on this disk is not in it. The copy
/// is a repository of its own, with all of it staged, so a step that calls git does not reach this one.
fn copy(root: &Path, name: &str) -> Result<PathBuf, String> {
    let to = root.join("target/demos").join(name);
    let temporary = to.with_extension("tmp"); // a name has letters, digits and `-`, no point
    for old in [&to, &temporary] {
        if old.exists() {
            fs::remove_dir_all(old).map_err(|e| format!("{}: {e}", old.display()))?;
        }
    }
    fs::create_dir_all(&temporary).map_err(|e| format!("{}: {e}", temporary.display()))?;
    let prefix = format!("--prefix=target/demos/{name}/");
    let out = || run(root, &["git", "checkout-index", "--all", &prefix]);
    let init = || own(&to, &["init", "-q"]);
    let add = || own(&to, &["add", "--all", "--force"]);
    let steps: [&dyn Fn() -> Result<Ran, String>; 3] = [&out, &init, &add];
    for step in steps {
        let ran = step()?;
        if ran.code != 0 {
            return Err(ran.text);
        }
    }
    Ok(to)
}

/// The real path of `part` in the copy. A link that leads out of the copy is an error, also one that
/// a step before this one has made.
fn within(copy: &Path, part: &Path) -> Result<PathBuf, String> {
    let real = |path: &Path| fs::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()));
    let to = real(&copy.join(part))?;
    if to.starts_with(real(copy)?) {
        Ok(to)
    } else {
        Err(format!("{}: leads out of the copy", part.display()))
    }
}

/// Type one step. A step that takes too long ends with code 124. Its temporary files go into a
/// folder of this demo, `target/demos/<name>.tmp`.
fn step(copy: &Path, place: &Environment, step: &Step) -> Result<String, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", copy.display());
    let place_of = fs::canonicalize(copy)
        .map_err(failed)?
        .with_extension("tmp");
    let temporary = fs::canonicalize(&place_of).map_err(failed)?;
    if temporary != place_of {
        return Err(format!("step {}: its temporary folder is a link", step.id));
    }
    let mut command = Command::new("timeout");
    command
        .arg(step.timeout_s.to_string())
        .args(["sh", "-c", &format!("exec 2>&1\n{}", step.line)])
        .env_clear()
        .envs(outside())
        .envs(&place.env)
        .env("TMPDIR", temporary)
        .current_dir(within(copy, Path::new(&place.workdir))?);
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
        let path = within(&copy, &Path::new(dir).join(file)).map_err(|e| format!("{file}: {e}"))?;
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

/// Every demo in `demos/<part>/<number>/`: its folder and its name.
///
/// # Errors
/// No demo, or a stray file.
pub fn all(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut found = Vec::new();
    for part in folders(&root.join("demos"))? {
        for number in folders(&root.join("demos").join(&part))? {
            found.push((format!("demos/{part}/{number}"), format!("{part}-{number}")));
        }
    }
    Ok(found)
}

/// Type every demo.
///
/// # Errors
/// No demo, a stray file, a step with another exit code, or other output than `commands.out`.
pub fn check(root: &Path) -> Result<String, String> {
    let all = all(root)?;
    for (dir, name) in &all {
        judge(root, dir, name).map_err(|reason| format!("{name}: {reason}"))?;
    }
    Ok(format!("ok {} demos", all.len()))
}
