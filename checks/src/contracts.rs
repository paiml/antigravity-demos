//! A contract without a test proves nothing: every test that a contract names is run here.

use crate::falsifiers::{self, Test, is_word};
use crate::shell::Runner;
use std::fs;
use std::path::Path;

/// The contract files, sorted by name. Anything else in the folder is an error, not skipped.
fn files(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join("contracts");
    let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == ".pv" && entry.file_type().map_err(failed)?.is_dir() {
            continue; // the cache of pv
        }
        if !name.strip_suffix("-v1.yaml").is_some_and(is_word) {
            return Err(format!("{name}: not a contract, <name>-v1.yaml"));
        }
        files.push(name.into_owned());
    }
    files.sort();
    Ok(files)
}

/// Run one test. cargo is green when no test has the name, so the count is part of the proof.
fn run_test(root: &Path, [package, file, name]: &Test, run: Runner) -> Result<(), String> {
    let words = [
        "cargo", "test", "--locked", "-p", package, "--test", file, name, "--", "--exact",
    ];
    let ran = run(root, &words)?;
    let one = "test result: ok. 1 passed; 0 failed; 0 ignored;";
    if ran.code != 0 || !ran.text.lines().any(|l| l.starts_with(one)) {
        return Err(format!("{}\n{}", words.join(" "), ran.text));
    }
    Ok(())
}

/// Validate one contract and run its tests. Gives how many there were.
fn judge(root: &Path, file: &str, run: Runner) -> Result<usize, String> {
    let valid = run(
        root,
        &["pv", "validate", "-q", &format!("contracts/{file}")],
    )?;
    if valid.code != 0 {
        return Err(format!("not valid:\n{}", valid.text));
    }
    let yaml = fs::read_to_string(root.join("contracts").join(file)).map_err(|e| e.to_string())?;
    let tests = falsifiers::read(&yaml)?;
    for test in &tests {
        run_test(root, test, run)?;
    }
    Ok(tests.len())
}

/// Validate every contract in `contracts/` and run every test it names.
///
/// # Errors
/// No contract, a contract that is not valid or names no test, a test that is red or does not exist.
pub fn check(root: &Path, run: Runner) -> Result<String, String> {
    let files = files(root)?;
    let mut count = 0;
    for file in &files {
        count += judge(root, file, run).map_err(|reason| format!("{file}: {reason}"))?;
    }
    if count == 0 {
        return Err("no contract in contracts/".to_string());
    }
    Ok(format!("ok {} contracts, {count} tests", files.len()))
}
