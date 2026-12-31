//! The answers of an MCP server, held against the ones that are written down.
//!
//! An answer is found by its id, so the order is free. The version number of the server must be
//! there as text, and may be another one: it changes with each release.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Each value of an answer, by its place in it, such as `/result/content[0]/text`.
type Places = BTreeMap<String, String>;

/// The step from an object to one of its parts. A name with another sign in it, such as a slash, is
/// written as in JSON, so that no two places look the same.
fn step(name: &str) -> String {
    let known = |c: char| c.is_ascii_alphanumeric() || "_-".contains(c);
    if !name.is_empty() && name.chars().all(known) {
        return format!("/{name}");
    }
    format!("/{}", Value::from(name))
}

/// The parts of an object or a list, each with the step to it: `/name` or `[number]`.
fn parts(value: &Value) -> Vec<(String, &Value)> {
    match value {
        Value::Object(all) => all.iter().map(|(name, part)| (step(name), part)).collect(),
        Value::Array(all) => (0..).map(|i: usize| format!("[{i}]")).zip(all).collect(),
        _ => Vec::new(),
    }
}

fn flat(value: &Value, place: &str, places: &mut Places) {
    let parts = parts(value);
    if parts.is_empty() {
        places.insert(place.to_string(), value.to_string());
    }
    for (step, part) in parts {
        flat(part, &format!("{place}{step}"), places);
    }
}

/// Where a server says what it is: in each answer of 2026-07-28, and in the first one of 2025-11-25.
const SERVER_INFO: [&str; 2] = [
    "/result/_meta/io.modelcontextprotocol~1serverInfo",
    "/result/serverInfo",
];

/// Put one word in place of the version number of the server. None if that is not there as text.
fn any_version(answer: &mut Value) -> Option<()> {
    for place in SERVER_INFO {
        if let Some(info) = answer.pointer_mut(place) {
            let version = info.get_mut("version").filter(|v| v.is_string())?;
            *version = Value::from("any");
        }
    }
    Some(())
}

/// The places of one answer.
fn places(answer: &Value) -> Places {
    let mut places = Places::new();
    flat(answer, "", &mut places);
    places
}

/// The answers in a file, by their id. Two with one id are an error, and so is a file without any.
fn read(root: &Path, file: &str) -> Result<BTreeMap<String, Places>, String> {
    let text = fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"))?;
    let mut answers = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let bad = |what: &str| format!("{file}: line {}: {what}", i + 1);
        let mut answer: Value = serde_json::from_str(line).map_err(|_| bad("not JSON"))?;
        any_version(&mut answer).ok_or_else(|| bad("a server without a version"))?;
        let id = answer
            .get("id")
            .map_or("none".to_string(), Value::to_string);
        if answers.insert(id, places(&answer)).is_some() {
            return Err(bad("a second answer with this id"));
        }
    }
    if answers.is_empty() {
        return Err(format!("{file}: no answer"));
    }
    Ok(answers)
}

/// Each place where two answers differ, with what was wanted and what came.
fn differences(id: &str, want: &Places, got: &Places) -> Vec<String> {
    let all: BTreeSet<&String> = want.keys().chain(got.keys()).collect();
    let text = |places: &Places, place| {
        places
            .get(place)
            .map_or("nothing".to_string(), String::clone)
    };
    all.into_iter()
        .filter(|place| want.get(*place) != got.get(*place))
        .map(|place| {
            let (want, got) = (text(want, place), text(got, place));
            format!("id {id}: {place}\n  wanted {want}\n  got    {got}")
        })
        .collect()
}

/// Hold the answers in `got` against those in `want`.
///
/// # Errors
/// Each place that differs, or a file that cannot be read.
pub fn check(root: &Path, want: &str, got: &str) -> Result<String, String> {
    let (want, got) = (read(root, want)?, read(root, got)?);
    let ids: BTreeSet<&String> = want.keys().chain(got.keys()).collect();
    let none = Places::new();
    let of = |answers: &BTreeMap<String, Places>, id| answers.get(id).unwrap_or(&none).clone();
    let wrong: Vec<String> = ids
        .iter()
        .flat_map(|id| differences(id, &of(&want, *id), &of(&got, *id)))
        .collect();
    if wrong.is_empty() {
        return Ok(format!("ok {} answers", want.len()));
    }
    Err(wrong.join("\n"))
}
