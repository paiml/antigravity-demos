//! The JSON that one run of `agy -p --output-format json` left in a file. A schema gives an answer
//! its form. Whether the run came to its end, and whether the answer is right, is checked here.

use serde_json::Value;
use std::fs;
use std::path::Path;

/// The named values of one JSON object.
type Fields = serde_json::Map<String, Value>;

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

/// What is wrong with one field that every run has.
fn field(run: &Value, name: &str, is_kind: Kind) -> Option<String> {
    match run.get(name) {
        None => Some(format!("{name}: missing")),
        Some(value) if !is_kind(value) => Some(format!("{name}: not its kind: {value}")),
        Some(_) => None,
    }
}

/// A field that only a run without a good end fills.
fn trouble(run: &Value, name: &str) -> Option<String> {
    let value = run.get(name)?;
    let none = name == "denied_actions" && value.as_array().is_some_and(Vec::is_empty);
    let empty = value.is_null() || none;
    (!empty).then(|| format!("{name}: {value}"))
}

/// Why the run did not come to a good end: each reason, not only the first. `agy` ends with exit 0
/// also when it was refused an action, so the exit code alone does not say this.
fn ending(run: &Value) -> Vec<String> {
    let status = run.get("status").filter(|s| *s != "SUCCESS");
    let troubles = ["error", "finished_reason", "denied_actions"];
    FIELDS
        .iter()
        .filter_map(|(name, is_kind)| field(run, name, *is_kind))
        .chain(status.map(|status| format!("status: {status}")))
        .chain(troubles.iter().filter_map(|name| trouble(run, name)))
        .collect()
}

/// Two values that are not the same. `80` and `80.0` are one number. Two whole numbers are compared
/// as they are: as `f64` two large ones could look the same.
fn value_differs(path: &str, said: &Value, right: &Value) -> Vec<String> {
    let one_number = (said.is_f64() || right.is_f64()) && said.as_f64() == right.as_f64();
    if one_number || said == right {
        Vec::new()
    } else {
        vec![format!("{path}: {said}, not {right}")]
    }
}

/// Every place where `said` is not `right`, with the way to it.
fn differ(path: &str, said: &Value, right: &Value) -> Vec<String> {
    match (said, right) {
        (Value::Object(said), Value::Object(right)) => fields_differ(path, said, right),
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => items_differ(path, a, b),
        _ => value_differs(path, said, right),
    }
}

/// The items that are wrong, in two lists of one length.
fn items_differ(path: &str, said: &[Value], right: &[Value]) -> Vec<String> {
    let pairs = said.iter().zip(right).enumerate();
    pairs
        .flat_map(|(i, (said, right))| differ(&format!("{path}[{i}]"), said, right))
        .collect()
}

/// The fields that are wrong or missing, and those that nobody asked for.
fn fields_differ(path: &str, said: &Fields, right: &Fields) -> Vec<String> {
    let wrong = right.iter().flat_map(|(name, right)| match said.get(name) {
        Some(said) => differ(&format!("{path}.{name}"), said, right),
        None => vec![format!("{path}.{name}: missing")],
    });
    let unknown = said.keys().filter(|name| !right.contains_key(*name));
    wrong
        .chain(unknown.map(|name| format!("{path}.{name}: not known")))
        .collect()
}

/// `text` if there is no fault. An answer that this repository made up says so.
fn verdict(run: &Value, text: String, faults: &[String]) -> Result<String, String> {
    if !faults.is_empty() {
        return Err(faults.join("\n    "));
    }
    let id = run.get("conversation_id").and_then(Value::as_str);
    Ok(if id.is_some_and(|id| id.starts_with("made-up")) {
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
        Some(said) => faults.extend(differ("answer", said, &right)),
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

/// One row of the answer. A line end in it, also at its end, would move every row below it.
fn row(row: &Value) -> Result<&str, String> {
    row.as_str()
        .filter(|text| !text.trim().is_empty() && !text.contains(['\n', '\r']))
        .ok_or_else(|| format!("not one line: {row}"))
}

/// The list in `structured_output.rows`, which must be the only field there.
fn list(run: &Value) -> Result<&Vec<Value>, String> {
    let said = run.get("structured_output").and_then(Value::as_object);
    let said = said.ok_or("structured_output: missing")?;
    if let Some(name) = said.keys().find(|name| *name != "rows") {
        return Err(format!("structured_output.{name}: not known"));
    }
    let rows = said.get("rows").and_then(Value::as_array);
    rows.ok_or_else(|| "structured_output.rows: missing".to_string())
}

/// The rows in the answer in `file`, one for each line of `diary`, ready to import. So line 4 of
/// the import is line 4 of the diary. Whether a row is right is not known here.
///
/// # Errors
/// As for [`ended`], no list of rows, a field beside it, a row that is not one line, a diary without
/// a line, or another count than the diary.
pub fn rows(root: &Path, file: &str, diary: &str) -> Result<String, String> {
    let run = json(root, file)?;
    let diary = fs::read_to_string(root.join(diary)).map_err(|e| format!("{diary}: {e}"))?;
    let faults = ending(&run);
    if !faults.is_empty() {
        return Err(faults.join("\n    "));
    }
    let rows = list(&run)?.iter().map(row).collect::<Result<Vec<_>, _>>()?;
    let lines = diary.lines().count();
    if lines == 0 || rows.len() != lines {
        return Err(format!(
            "{} rows for {lines} lines of the diary",
            rows.len()
        ));
    }
    Ok(rows.join("\n"))
}
