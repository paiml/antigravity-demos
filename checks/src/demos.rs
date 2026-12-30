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

/// Forget where the repository of the caller is.
const OWN: [&str; 9] = [
    "env",
    "-u",
    "GIT_DIR",
    "-u",
    "GIT_WORK_TREE",
    "-u",
    "GIT_INDEX_FILE",
    "-u",
    "GIT_COMMON_DIR",
];

/// A copy of all that git has staged or committed. What is only on this disk is not in it. The copy
/// is a repository of its own, with all of it staged, so a step that calls git does not reach this one.
/// In a git hook the names in `OWN` lead to this repository; the copy must not see them.
fn copy(root: &Path, name: &str) -> Result<PathBuf, String> {
    let to = root.join("target/demos").join(name);
    let temporary = to.with_extension("tmp");
    for old in [&to, &temporary] {
        if old.exists() {
            fs::remove_dir_all(old).map_err(|e| format!("{}: {e}", old.display()))?;
        }
    }
    fs::create_dir_all(&temporary).map_err(|e| format!("{}: {e}", temporary.display()))?;
    let prefix = format!("--prefix=target/demos/{name}/");
    let words: [(&Path, &[&str], &[&str]); 3] = [
        (root, &["git", "checkout-index", "--all", &prefix], &[]),
        (&to, &OWN, &["git", "init", "-q"]),
        (&to, &OWN, &["git", "add", "--all", "--force"]),
    ];
    for (dir, first, rest) in words {
        let ran = run(dir, &[first, rest].concat())?;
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

/// What a step sees of the outside: where the programs are. The rest is in `steps.toml`.
fn outside() -> impl Iterator<Item = (&'static str, OsString)> {
    let names = ["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"];
    names.into_iter().filter_map(|n| Some((n, var_os(n)?)))
}

/// Type one step. A step that takes too long ends with code 124. Its temporary files go into a
/// folder of this demo, `target/demos/<name>.tmp`.
fn step(copy: &Path, place: &Environment, step: &Step) -> Result<String, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", copy.display());
    let temporary = fs::canonicalize(copy.with_extension("tmp")).map_err(failed)?;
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

/// Type every demo in `demos/<part>/<number>/`.
///
/// # Errors
/// No demo, a stray file, a step with another exit code, or other output than `commands.out`.
pub fn check(root: &Path) -> Result<String, String> {
    let mut count = 0;
    for part in folders(&root.join("demos"))? {
        for number in folders(&root.join("demos").join(&part))? {
            let name = format!("{part}-{number}");
            judge(root, &format!("demos/{part}/{number}"), &name)
                .map_err(|reason| format!("{name}: {reason}"))?;
            count += 1;
        }
    }
    Ok(format!("ok {count} demos"))
}
