//! Every demo is typed again, in a clean copy of the repository, and must print its `commands.out`.

use crate::shell::{Ran, collect};
use crate::steps::{self, Environment, Step};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The folders in `dir`, sorted. A file beside them is an error, not skipped.
fn folders(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).map_err(failed)? {
        let path = entry.map_err(failed)?.path();
        if !path.is_dir() {
            return Err(format!("{}: not a folder", path.display()));
        }
        found.push(path);
    }
    found.sort();
    Ok(found)
}

/// A copy of all that git has staged or committed. What is only on this disk is not in it.
fn copy(root: &Path, name: &str) -> Result<PathBuf, String> {
    let to = root.join("target/demos").join(name);
    if to.exists() {
        fs::remove_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    let mut git = Command::new("git");
    git.args(["checkout-index", "--all"])
        .arg(format!("--prefix=target/demos/{name}/"))
        .current_dir(root);
    match collect(&mut git)? {
        Ran { code: 0, .. } => Ok(to),
        ran => Err(ran.text),
    }
}

/// Type one step. A step that takes too long ends with code 124.
fn step(copy: &Path, place: &Environment, step: &Step) -> Result<String, String> {
    let mut command = Command::new("timeout");
    command
        .arg(step.timeout_s.to_string())
        .args(["sh", "-c", &format!("exec 2>&1\n{}", step.line)])
        .envs(&place.env)
        .current_dir(copy.join(&place.workdir));
    let ran = collect(&mut command)?;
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

/// Type one demo and compare. What it printed stays in `target/demos/<name>.out`.
fn judge(root: &Path, dir: &Path, name: &str) -> Result<(), String> {
    let read = |file: &str| {
        let path = dir.join(file);
        fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))
    };
    let demo = steps::read(&read("steps.toml")?, name)?;
    let copy = copy(root, name)?;
    let typed = |s| step(&copy, &demo.environment, s);
    let seen = demo
        .steps
        .iter()
        .map(typed)
        .collect::<Result<String, _>>()?;
    let kept = copy.with_extension("out");
    fs::write(&kept, &seen).map_err(|e| format!("{}: {e}", kept.display()))?;
    if seen != read("commands.out")? {
        return Err(format!(
            "commands.out is not what it prints: {}",
            kept.display()
        ));
    }
    Ok(())
}

/// Type every demo in `demos/<part>/<number>/`.
///
/// # Errors
/// No demo, a stray file, a step with another exit code, or other output than `commands.out`.
pub fn check(root: &Path) -> Result<String, String> {
    let mut count = 0;
    for part in folders(&root.join("demos"))? {
        for dir in folders(&part)? {
            let last = |p: &Path| {
                p.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            };
            let name = format!("{}-{}", last(&part), last(&dir));
            judge(root, &dir, &name).map_err(|reason| format!("{name}: {reason}"))?;
            count += 1;
        }
    }
    if count == 0 {
        return Err("no demo in demos/".to_string());
    }
    Ok(format!("ok {count} demos"))
}
