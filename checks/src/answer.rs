//! The JSON that one run of `agy -p --output-format json` left in a file. A schema gives an answer
//! its form. Whether the run came to its end, and whether the answer is right, is checked here.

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

/// Whether two values are the same. `80` and `80.0` are one number.
fn same(said: &Value, right: &Value) -> bool {
    match (said.as_f64(), right.as_f64()) {
        (Some(said), Some(right)) => said == right,
        _ => said == right,
    }
}

/// Every place where `said` is not `right`, with the way to it.
fn differ(path: &str, said: &Value, right: &Value, faults: &mut Vec<String>) {
    match (said, right) {
        (Value::Object(said), Value::Object(right)) => {
            for (name, right) in right {
                match said.get(name) {
                    Some(said) => differ(&format!("{path}.{name}"), said, right, faults),
                    None => faults.push(format!("{path}.{name}: missing")),
                }
            }
            let unknown = said.keys().filter(|name| !right.contains_key(*name));
            faults.extend(unknown.map(|name| format!("{path}.{name}: not known")));
        }
        (Value::Array(said), Value::Array(right)) if said.len() == right.len() => {
            for (i, (said, right)) in said.iter().zip(right).enumerate() {
                differ(&format!("{path}[{i}]"), said, right, faults);
            }
        }
        _ if same(said, right) => {}
        _ => faults.push(format!("{path}: {said}, not {right}")),
    }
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

/// Hold the answer in `file` against the right one, which the tool itself has printed.
///
/// # Errors
/// As for [`ended`], and every place where the answer is another one.
pub fn check(root: &Path, file: &str, right: &str) -> Result<String, String> {
    let (run, right) = (json(root, file)?, json(root, right)?);
    let mut faults = ending(&run);
    match run.get("structured_output") {
        Some(said) => differ("answer", said, &right, &mut faults),
        None => faults.push("structured_output: missing".to_string()),
    }
    verdict(&run, "ok answer".to_string(), &faults)
}

/// Hold the last line of a plain answer against the last line that the tool prints. What stands
/// above it is for a reader; nothing here judges it.
///
/// # Errors
/// No line, or another one.
pub fn last(root: &Path, answer: &str, right: &str) -> Result<String, String> {
    let line = |file: &str| {
        let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
        let last = text.trim_end().lines().last().map(str::to_string);
        last.ok_or_else(|| format!("{file}: no line"))
    };
    let (said, right) = (line(answer)?, line(right)?);
    if said == right {
        Ok(format!("ok last line: {said}"))
    } else {
        Err(format!("last line: {said}\n    not: {right}"))
    }
}

/// The rows in the answer in `file`, one for each line of `diary`, ready to import. So line 4 of
/// the import is line 4 of the diary. Whether a row is right is not known here.
///
/// # Errors
/// As for [`ended`], no list of rows, a row that is not one line, or another count than the diary.
pub fn rows(root: &Path, file: &str, diary: &str) -> Result<String, String> {
    let run = json(root, file)?;
    let diary = fs::read_to_string(root.join(diary)).map_err(|e| format!("{diary}: {e}"))?;
    let faults = ending(&run);
    if !faults.is_empty() {
        return Err(faults.join("\n    "));
    }
    let rows = run
        .pointer("/structured_output/rows")
        .and_then(Value::as_array)
        .ok_or("structured_output.rows: missing")?;
    let line = |row: &Value| {
        let text = row.as_str().filter(|text| text.lines().count() == 1);
        text.map(str::to_string)
            .ok_or_else(|| format!("not one line: {row}"))
    };
    let rows = rows.iter().map(line).collect::<Result<Vec<_>, _>>()?;
    let lines = diary.lines().count();
    if rows.len() != lines {
        return Err(format!(
            "{} rows for {lines} lines of the diary",
            rows.len()
        ));
    }
    Ok(rows.join("\n"))
}
