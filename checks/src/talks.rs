//! The ids of the conversations of one recording, one in a line, in the order in which they were
//! seen: the first, the continued, the new, and at the end the resumed one.

use std::fs;
use std::path::Path;

/// The form of an id: 36 signs, in five groups or more. The file also picks the lines of a list, by
/// `grep -F -f`, and there an empty line would let every conversation of the machine through.
fn is_id(line: &str) -> bool {
    let groups: Vec<&str> = line.split('-').collect();
    let sign = |c: char| c.is_ascii_digit() || c.is_ascii_lowercase();
    let filled = |group: &&str| !group.is_empty() && group.chars().all(sign);
    line.len() == 36 && groups.len() > 4 && groups.iter().all(filled)
}

/// The ids in `text`. Only `\n` ends a line: `grep` would take a `\r` as a part of the id.
fn ids(text: &str) -> Result<Vec<&str>, String> {
    let lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    let one = |(at, id)| {
        if is_id(id) {
            Ok(id)
        } else {
            Err(format!("line {}: not an id", at + 1))
        }
    };
    lines.enumerate().map(one).collect()
}

/// What is wrong with the order. A resumed one is looked at if there is one.
fn order(ids: &[&str]) -> Option<&'static str> {
    let first = ids.first();
    if ids.get(1) != first {
        Some("the continued conversation is not the first one")
    } else if ids.get(2) == first {
        Some("the new conversation is the first one")
    } else if ids.get(3).is_some_and(|id| Some(id) != first) {
        Some("the resumed conversation is not the first one")
    } else {
        None
    }
}

/// Hold the ids in `file` against what `-c` and `-r` promise. `starts` says how many there must be:
/// 3 before the last start, 4 at the end. So a start that is missing is never taken for a good one.
///
/// # Errors
/// A line that is no id, another count, or a conversation that is not the one it must be.
pub fn check(root: &Path, file: &str, starts: &str) -> Result<String, String> {
    if !["3", "4"].contains(&starts) {
        return Err(format!("{starts} starts: say 3 or 4"));
    }
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    let ids = ids(&text)?;
    if ids.len().to_string() != starts {
        return Err(format!("{} ids, not {starts}", ids.len()));
    }
    if let Some(fault) = order(&ids) {
        return Err(fault.to_string());
    }
    let made_up = if ids.iter().any(|id| id.starts_with("made-up")) {
        " (made up, not from a session)"
    } else {
        ""
    };
    Ok(format!("ok {starts} starts, 2 conversations{made_up}"))
}
