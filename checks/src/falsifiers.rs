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

/// One test: the package, the test file and the name of the test.
pub type Test<'a> = [&'a str; 3];

/// Letters, digits, `_`, `-` and `:`, and no `-` in front: a name, never an option.
#[must_use]
pub fn is_word(text: &str) -> bool {
    let fits = |c: char| c.is_ascii_alphanumeric() || "_-:".contains(c);
    !text.is_empty() && !text.starts_with('-') && text.chars().all(fits)
}

/// The test in `cargo test -p <package> --test <file> <name> -- --exact`, and in nothing else.
fn test(line: &str) -> Result<Test<'_>, String> {
    let words: Vec<&str> = line.split(' ').collect();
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
        ] if [package, file, name].into_iter().all(is_word) => Ok([package, file, name]),
        _ => Err(format!("not one exact cargo test: {line}")),
    }
}

/// It begins with a letter or a digit, so it is no quote, block or list, and ends with its line.
fn is_plain(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphanumeric())
}

/// A plain value, or a quote or a list that closes on its own line.
fn is_closed(value: &str) -> bool {
    let between = |open, close| value.strip_prefix(open)?.strip_suffix(close);
    let in_list = |c: char| c.is_ascii_alphanumeric() || " ,.()_-".contains(c);
    is_plain(value)
        || between('\'', '\'').is_some_and(|v| !v.contains('\''))
        || between('[', ']').is_some_and(|v| v.chars().all(in_list))
}

/// `key:`, `key: value` or `- item`. No such line runs on, so none can hide the lines below it.
fn is_whole(line: &str) -> bool {
    let line = line.trim_start_matches(' ');
    let line = line.strip_prefix("- ").unwrap_or(line);
    match line.split_once(": ") {
        Some((key, value)) => is_word(key) && is_closed(value),
        None => is_plain(line),
    }
}

/// Every test under `falsification_tests:`.
///
/// # Errors
/// Any other form than the one above, no entry, or a test that is another command.
pub fn read(yaml: &str) -> Result<Vec<Test<'_>>, String> {
    let ascii = |l: &str| l.chars().all(|c| c != '\\' && matches!(c, ' '..='~'));
    let mut all = yaml.split_terminator('\n');
    if let Some(line) = all.find(|l| !ascii(l) || !is_whole(l)) {
        return Err(format!("not a plain line: {line:?}"));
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
            let line = lines.next().unwrap_or_default();
            let value = line.strip_prefix(key).filter(|v| is_plain(v));
            *slot = value.ok_or_else(|| format!("wanted `{key}` and a plain value: {line:?}"))?;
        }
        tests.push(test(entry[3])?);
    }
    if tests.is_empty() {
        return Err("names no test".to_string());
    }
    Ok(tests)
}
