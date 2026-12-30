//! Nothing private in a public repository: no key, no home folder, no mail address.
//!
//! Every pattern is cut in two here, so that this file does not find itself.

use crate::shell;
use std::path::Path;

/// How a private text begins, in two halves, and how many characters must follow to count.
const STARTS: [(&str, &str, usize); 14] = [
    ("AI", "za", 30),
    ("s", "k-", 20),
    ("gh", "p_", 20),
    ("gh", "s_", 20),
    ("gh", "o_", 20),
    ("gh", "u_", 20),
    ("gh", "r_", 20),
    ("github", "_pat_", 20),
    ("AK", "IA", 16),
    ("AS", "IA", 16),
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
            // Only this one is also the end of a word: "task-", "disk-".
            let word = b == "k-" && line[..at].ends_with(|c: char| c.is_ascii_alphabetic());
            let rest = line[at + start.len()..].chars();
            !word && rest.take_while(|c| is_part(*c)).count() >= least
        };
        if line.match_indices(&start).any(long) {
            return Some(format!("begins with {start}"));
        }
    }
    has_address(line).then(|| "a mail address".to_string())
}

/// Look at one file as git keeps it, not as it is on this disk: `entry` is a line of `ls-files -s`.
fn file(root: &Path, entry: &str) -> Result<(), String> {
    let (about, name) = entry.split_once('\t').unwrap_or_default();
    if let Some(kind) = fault(name) {
        return Err(format!("the name of a file: {kind}"));
    }
    let mut about = about.split(' ');
    let (mode, blob) = (about.next(), about.next().unwrap_or_default());
    if mode == Some("120000") {
        return Err(format!("{name}: a link"));
    }
    let text = shell::run(root, &["git", "cat-file", "blob", blob])?;
    if text.code != 0 {
        return Err(format!("{name}: {}", text.text));
    }
    let mut lines = text.text.lines().enumerate();
    match lines.find_map(|(i, line)| Some((i, fault(line)?))) {
        Some((i, kind)) => Err(format!("{name}:{}: {kind}", i + 1)),
        None => Ok(()),
    }
}

/// Read every file that git knows, staged or committed. A link is refused: it can point anywhere.
///
/// # Errors
/// A private text, with its file and line, or no file at all.
pub fn check(root: &Path) -> Result<String, String> {
    let list = shell::run(root, &["git", "ls-files", "-s", "-z"])?;
    let entries: Vec<&str> = list.text.split_terminator('\0').collect();
    if list.code != 0 || entries.is_empty() {
        return Err(format!("no file to look at\n{}", list.text));
    }
    for entry in &entries {
        file(root, entry)?;
    }
    Ok(format!("ok {} files", entries.len()))
}
