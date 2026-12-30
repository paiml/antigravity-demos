//! Nothing private in a public repository: no key, no home folder, no mail address.
//!
//! Every pattern is cut in two here, so that this file does not find itself.

use crate::shell;
use std::fs;
use std::path::Path;

/// How a private text begins, in two halves, and how many characters must follow to count.
const STARTS: [(&str, &str, usize); 10] = [
    ("AI", "za", 30),
    ("s", "k-", 20),
    ("gh", "p_", 20),
    ("gh", "s_", 20),
    ("github", "_pat_", 20),
    ("AK", "IA", 16),
    ("-----BEG", "IN ", 1),
    ("/ho", "me/", 1),
    ("/Use", "rs/", 1),
    ("/mn", "t/", 1),
];

/// Letters, digits, `_` and `-`: what a key or a folder name is made of.
fn is_part(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Whether `line` holds a mail address: a name, an at sign, and a host with a dot in it.
fn has_address(line: &str) -> bool {
    line.match_indices('@').any(|(at, _)| {
        let before = line[..at].chars().next_back().is_some_and(is_part);
        let host = line[at + 1..].split(|c| !is_part(c) && c != '.').next();
        let dot = host.and_then(|h| h.trim_end_matches('.').split_once('.'));
        before && dot.is_some_and(|(name, end)| !name.is_empty() && !end.is_empty())
    })
}

/// What is private in `line`, by its kind. The text itself is never printed.
fn fault(line: &str) -> Option<String> {
    for (a, b, least) in STARTS {
        let start = format!("{a}{b}");
        let long = |(at, _): (usize, &str)| {
            let word = line[..at].chars().next_back().is_some_and(is_part);
            let rest = line[at + start.len()..].chars();
            !word && rest.take_while(|c| is_part(*c)).count() >= least
        };
        if line.match_indices(&start).any(long) {
            return Some(format!("begins with {start}"));
        }
    }
    has_address(line).then(|| "a mail address".to_string())
}

/// Read every file that git knows, staged or committed.
///
/// # Errors
/// A private text, with its file and line, or no file at all.
pub fn check(root: &Path) -> Result<String, String> {
    let list = shell::run(root, &["git", "-c", "core.quotePath=off", "ls-files"])?;
    if list.code != 0 || list.text.is_empty() {
        return Err(format!("no file to look at\n{}", list.text));
    }
    for file in list.text.lines() {
        let bytes = fs::read(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        for (i, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if let Some(kind) = fault(line).or_else(|| fault(file)) {
                return Err(format!("{file}:{}: {kind}", i + 1));
            }
        }
    }
    Ok(format!("ok {} files", list.text.lines().count()))
}
