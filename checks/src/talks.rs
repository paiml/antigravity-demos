//! The ids of the conversations of one recording, one in a line, in the order in which they were
//! seen: the first, the continued, the new, and at the end the resumed one.

use std::fs;
use std::path::Path;

/// The form of an id. The file also picks the lines of a list, by `grep -F -f`, and there an empty
/// line would let every conversation of the machine through.
fn is_id(line: &str) -> bool {
    let sign = |c: char| c == '-' || c.is_ascii_digit() || c.is_ascii_lowercase();
    line.len() == 36 && line.chars().all(sign)
}

/// Hold the ids in `file` against what `-c` and `-r` promise. Before the last start there are three.
///
/// # Errors
/// A line that is no id, another count, or a conversation that is not the one it must be.
pub fn check(root: &Path, file: &str) -> Result<String, String> {
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    let ids: Vec<&str> = text.lines().collect();
    if let Some(at) = ids.iter().position(|id| !is_id(id)) {
        return Err(format!("line {}: not an id", at + 1));
    }
    let [first, continued, new, resumed @ ..] = &ids[..] else {
        return Err(format!("{} ids, not 3 or 4", ids.len()));
    };
    if resumed.len() > 1 {
        return Err(format!("{} ids, not 3 or 4", ids.len()));
    }
    if continued != first {
        return Err("the continued conversation is not the first one".to_string());
    }
    if new == first {
        return Err("the new conversation is the first one".to_string());
    }
    if resumed.iter().any(|id| id != first) {
        return Err("the resumed conversation is not the first one".to_string());
    }
    let made_up = if first.starts_with("made-up") {
        " (made up, not from a session)"
    } else {
        ""
    };
    Ok(format!("ok {} starts, 2 conversations{made_up}", ids.len()))
}
