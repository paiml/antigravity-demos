//! A contract without a test proves nothing: every test that a contract names is run here.

use crate::shell::Runner;
use std::fs;
use std::path::Path;

/// The command lines behind `test:` in a contract.
fn tests_of(yaml: &str) -> Vec<&str> {
    yaml.lines()
        .filter_map(|line| line.trim_start().strip_prefix("test: "))
        .collect()
}

/// The contract files, sorted by name.
fn files(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join("contracts");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with("-v1.yaml"))
        .collect();
    files.sort();
    Ok(files)
}

/// Run one test. cargo is green when no test has the name, so the count is part of the proof.
fn run_test(root: &Path, test: &str, run: Runner) -> Result<(), String> {
    if !test.starts_with("cargo test ") || !test.ends_with(" -- --exact") {
        return Err(format!("not one exact cargo test: {test}"));
    }
    let ran = run(root, test)?;
    if ran.code != 0 || !ran.text.contains("test result: ok. 1 passed") {
        return Err(format!("{test}\n{}", ran.text));
    }
    Ok(())
}

/// Validate one contract and run its tests. Gives how many there were.
fn judge(root: &Path, file: &str, run: Runner) -> Result<usize, String> {
    let valid = run(root, &format!("pv validate -q contracts/{file}"))?;
    if valid.code != 0 {
        return Err(format!("not valid:\n{}", valid.text));
    }
    let yaml = fs::read_to_string(root.join("contracts").join(file)).map_err(|e| e.to_string())?;
    let tests = tests_of(&yaml);
    if tests.is_empty() {
        return Err("names no test".to_string());
    }
    for test in &tests {
        run_test(root, test, run)?;
    }
    Ok(tests.len())
}

/// Validate each `contracts/*-v1.yaml` and run every test it names.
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
