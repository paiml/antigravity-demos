//! A contract without a test proves nothing: every test that a contract names is run here.
//!
//! What stands in a contract reaches a shell only after each word of it was checked.

use crate::shell::Runner;
use std::fs;
use std::path::Path;

/// Letters, digits, `_`, `-` and `:`. Nothing that a shell reads as more than a word.
fn is_word(text: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || "_-:".contains(c);
    !text.is_empty() && !text.starts_with('-') && text.chars().all(fits)
}

/// The test of each entry under `falsification_tests:`. An entry without exactly one is an error.
fn tests_of(yaml: &str) -> Result<Vec<&str>, String> {
    let mut entries: Vec<Vec<&str>> = Vec::new();
    let section = yaml.lines().skip_while(|l| *l != "falsification_tests:");
    for line in section.skip(1).take_while(|l| l.starts_with([' ', '-'])) {
        if line.trim_start().starts_with('-') {
            entries.push(Vec::new());
        }
        let test = line.trim_start().strip_prefix("test: ");
        if let (Some(entry), Some(test)) = (entries.last_mut(), test) {
            entry.push(test);
        }
    }
    let one = |(i, entry): (usize, &Vec<&'_ str>)| match entry[..] {
        [_] => Ok(()),
        _ => Err(format!("entry {} has not exactly one `test:` line", i + 1)),
    };
    entries.iter().enumerate().try_for_each(one)?;
    Ok(entries.concat())
}

/// The contract files, sorted by name. Anything else in the folder is an error, not skipped.
fn files(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join("contracts");
    let failed = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).map_err(failed)? {
        let name = entry.map_err(failed)?.file_name();
        let name = name.to_string_lossy();
        if name == ".pv" {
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
fn run_test(root: &Path, test: &str, run: Runner) -> Result<(), String> {
    let words: Vec<&str> = test.split(' ').collect();
    let line = match words[..] {
        [
            "cargo",
            "test",
            "-p",
            package,
            "--test",
            file,
            name,
            "--",
            "--exact",
        ] if [package, file, name].into_iter().all(is_word) => {
            format!("cargo test --locked -p {package} --test {file} {name} -- --exact")
        }
        _ => return Err(format!("not one exact cargo test: {test}")),
    };
    let ran = run(root, &line)?;
    if ran.code != 0 || !ran.text.contains("ok. 1 passed; 0 failed; 0 ignored") {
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
    let tests = tests_of(&yaml)?;
    if tests.is_empty() {
        return Err("names no test".to_string());
    }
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
