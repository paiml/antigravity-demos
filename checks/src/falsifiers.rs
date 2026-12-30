//! The tests that a contract names. YAML can write one list in many ways, and a reader that knows
//! only some of them loses entries. So one form is allowed here, and every other line is an error.

/// The lines of an entry, in this order. The value stands behind them, on the same line.
const ENTRY: [&str; 5] = [
    "  - id: ",
    "    rule: ",
    "    prediction: ",
    "    test: ",
    "    if_fails: ",
];

/// Letters, digits, `_`, `-` and `:`, and no `-` in front: a name, never an option.
#[must_use]
pub fn is_word(text: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || "_-:".contains(c);
    !text.is_empty() && !text.starts_with('-') && text.chars().all(fits)
}

/// The words of `cargo test -p <package> --test <file> <name> -- --exact`, and of nothing else.
fn words(test: &str) -> Result<Vec<&str>, String> {
    let words: Vec<&str> = test.split(' ').collect();
    match words[..] {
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
        ] if [package, file, name].into_iter().all(is_word) => Ok(words),
        _ => Err(format!("not one exact cargo test: {test}")),
    }
}

/// The value behind `key`. It begins with a letter or a digit, so it is no quote, block or list,
/// and ends where the line ends.
fn value<'a>(line: Option<&'a str>, key: &str) -> Result<&'a str, String> {
    line.and_then(|l| l.strip_prefix(key))
        .filter(|v| v.starts_with(|c: char| c.is_ascii_alphanumeric()))
        .ok_or_else(|| format!("wanted `{key}` and a plain value, found {line:?}"))
}

/// The test of every entry under `falsification_tests:`, each as its words.
///
/// # Errors
/// Any other form than the one above, no entry, or a test that is another command.
pub fn read(yaml: &str) -> Result<Vec<Vec<&str>>, String> {
    if let Some(c) = yaml
        .chars()
        .find(|c| *c == '\\' || !matches!(c, '\n' | ' '..='~'))
    {
        return Err(format!("{c:?}: not plain text"));
    }
    if yaml.matches("falsification_tests").count() != 1 {
        return Err("not one list of falsification_tests".to_string());
    }
    let lines = yaml.lines().skip_while(|l| *l != "falsification_tests:");
    let mut lines = lines.skip(1).peekable();
    let mut tests = Vec::new();
    while lines.next_if_eq(&"qa_gate:").is_none() {
        let mut entry = [""; 5];
        for (slot, key) in entry.iter_mut().zip(ENTRY) {
            *slot = value(lines.next(), key)?;
        }
        tests.push(words(entry[3])?);
    }
    if tests.is_empty() {
        return Err("names no test".to_string());
    }
    Ok(tests)
}
