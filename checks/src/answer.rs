//! The JSON that one run of `agy -p --output-format json` left in a file. A schema gives an answer
//! its form. Whether the run came to its end is checked here.

use serde_json::Value;
use std::fs;
use std::path::Path;

/// The fields that Google's documents name for every run, and what each one is.
type Kind = fn(&Value) -> bool;
const FIELDS: [(&str, Kind); 6] = [
    ("conversation_id", Value::is_string),
    ("status", Value::is_string),
    ("response", Value::is_string),
    ("duration_seconds", Value::is_number),
    ("num_turns", Value::is_number),
    ("usage", Value::is_object),
];

fn json(root: &Path, file: &str) -> Result<Value, String> {
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))
}

/// Why the run did not come to a good end: each reason, not only the first. `agy` ends with exit 0
/// also when it was refused an action, so the exit code alone does not say this.
fn ending(run: &Value) -> Vec<String> {
    let mut faults = Vec::new();
    for (name, is_kind) in FIELDS {
        match run.get(name) {
            None => faults.push(format!("{name}: missing")),
            Some(value) if !is_kind(value) => faults.push(format!("{name}: not its kind: {value}")),
            Some(_) => {}
        }
    }
    if let Some(status) = run.get("status").filter(|s| *s != "SUCCESS") {
        faults.push(format!("status: {status}"));
    }
    for name in ["error", "finished_reason", "denied_actions"] {
        let empty = |v: &Value| v.is_null() || v.as_array().is_some_and(Vec::is_empty);
        if let Some(value) = run.get(name).filter(|v| !empty(v)) {
            faults.push(format!("{name}: {value}"));
        }
    }
    faults
}

/// `text` if there is no fault. An answer that this repository made up says so.
fn verdict(run: &Value, text: String, faults: &[String]) -> Result<String, String> {
    if !faults.is_empty() {
        return Err(faults.join("\n    "));
    }
    let made_up = run.get("conversation_id").is_some_and(|id| id == "made-up");
    Ok(if made_up {
        format!("{text} (made up, no answer of an agent)")
    } else {
        text
    })
}

/// Hold the run in `file` against what a run must be that came to its end.
///
/// # Errors
/// Every field that is missing or wrong, a time limit that was met, an action that was refused.
pub fn ended(root: &Path, file: &str) -> Result<String, String> {
    let run = json(root, file)?;
    verdict(&run, "ok ended".to_string(), &ending(&run))
}
