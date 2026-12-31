//! The schema that is sent with a prompt, held against what the tool itself prints. If the two do
//! not fit, no right answer can fit the schema either. Only the words that these schemas use are
//! known here; another word is a fault, not a pass.

use serde_json::Value;
use std::fs;
use std::path::Path;

const WORDS: [&str; 7] = [
    "type",
    "description",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "enum",
];

fn json(root: &Path, file: &str) -> Result<Value, String> {
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))
}

/// The names in `required`, or none.
fn required(schema: &Value) -> Vec<&str> {
    let names = schema.get("required").and_then(Value::as_array);
    names
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// An object that may leave a field out, or bring one along, says less than the tool does.
fn object(path: &str, schema: &Value, value: &Value) -> Vec<String> {
    let (Some(fields), Some(value)) = (schema["properties"].as_object(), value.as_object()) else {
        return vec![format!("{path}: not an object with known fields")];
    };
    let must = required(schema);
    let open = (schema["additionalProperties"] != false)
        .then(|| format!("{path}: the schema lets unknown fields in"));
    let optional = fields.keys().filter(|name| !must.contains(&name.as_str()));
    let unknown = value.keys().filter(|name| !fields.contains_key(*name));
    let below = fields.iter().flat_map(|(name, schema)| {
        let path = format!("{path}.{name}");
        match value.get(name) {
            Some(value) => faults(&path, schema, value),
            None => vec![format!("{path}: missing")],
        }
    });
    open.into_iter()
        .chain(optional.map(|name| format!("{path}.{name}: not required")))
        .chain(unknown.map(|name| format!("{path}.{name}: not in the schema")))
        .chain(below)
        .collect()
}

fn array(path: &str, schema: &Value, value: &Value) -> Vec<String> {
    let Some(items) = value.as_array().filter(|items| !items.is_empty()) else {
        return vec![format!("{path}: not a list with something in it")];
    };
    let one = |(at, item)| faults(&format!("{path}[{at}]"), &schema["items"], item);
    items.iter().enumerate().flat_map(one).collect()
}

/// A single value: its kind, and one of the words that are allowed.
fn single(path: &str, schema: &Value, value: &Value) -> Vec<String> {
    let kind = match schema["type"].as_str() {
        Some("string") => value.is_string(),
        Some("integer") => value.is_u64() || value.is_i64(),
        Some("number") => value.is_number(),
        _ => false,
    };
    let words = schema["enum"].as_array();
    if kind && words.is_none_or(|words| words.contains(value)) {
        Vec::new()
    } else {
        vec![format!("{path}: {value} does not fit {schema}")]
    }
}

/// Every place where `value` does not fit `schema`, with the way to it.
fn faults(path: &str, schema: &Value, value: &Value) -> Vec<String> {
    let words = schema
        .as_object()
        .into_iter()
        .flat_map(|words| words.keys());
    let unknown = words.filter(|word| !WORDS.contains(&word.as_str()));
    let found = match schema["type"].as_str() {
        Some("object") => object(path, schema, value),
        Some("array") => array(path, schema, value),
        _ => single(path, schema, value),
    };
    unknown
        .map(|word| format!("{path}: {word} is not known to this check"))
        .chain(found)
        .collect()
}

/// Hold the schema in `file` against the value in `right`. If `right` is a run of `agy`, its
/// `structured_output` is the value.
///
/// # Errors
/// No JSON, and every place where the two do not fit.
pub fn check(root: &Path, file: &str, right: &str) -> Result<String, String> {
    let (schema, right) = (json(root, file)?, json(root, right)?);
    let value = right.get("structured_output").unwrap_or(&right);
    let faults = faults("answer", &schema, value);
    if faults.is_empty() {
        Ok("ok schema".to_string())
    } else {
        Err(faults.join("\n    "))
    }
}
