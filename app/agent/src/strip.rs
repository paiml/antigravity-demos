//! Take out of a stored session what belongs to an account: real ids, signatures, and each field of
//! an answer that we do not know. The same id gets the same new name in every file.

use crate::store::json;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// What stays of an answer. The rest goes, and its name is told.
const KEPT: [&str; 12] = [
    "agent",
    "created",
    "environment_id",
    "id",
    "model",
    "object",
    "previous_interaction_id",
    "role",
    "status",
    "steps",
    "updated",
    "usage",
];

/// The ids that were seen, each with its new name.
#[derive(Default)]
struct Names(Vec<(String, String)>);

impl Names {
    /// The new name of `id`: its kind, and a number.
    fn of(&mut self, kind: &str, id: &str) -> String {
        if let Some((_, name)) = self.0.iter().find(|(known, _)| known == id) {
            return name.clone();
        }
        let same = self.0.iter().filter(|(_, name)| name.starts_with(kind));
        let name = format!("{kind}-{}", same.count() + 1);
        self.0.push((id.to_string(), name.clone()));
        name
    }

    fn replace(&mut self, value: &mut Value, kind: &str) {
        if let Some(id) = value.as_str() {
            *value = Value::from(self.of(kind, id));
        }
    }

    /// Rename in one step, or in one result that we sent.
    fn step(&mut self, step: &mut Value) {
        for (key, value) in step.as_object_mut().into_iter().flatten() {
            match key.as_str() {
                "id" | "call_id" => self.replace(value, "call"),
                "signature" => *value = Value::from("removed"),
                _ => {}
            }
        }
    }

    /// Rename in a whole request or answer.
    fn file(&mut self, file: &mut Value) {
        for (key, value) in file.as_object_mut().into_iter().flatten() {
            if let Some(kind) = kind(key, value) {
                self.replace(value, kind);
            }
        }
        for key in ["steps", "input"] {
            let steps = file.get_mut(key).and_then(Value::as_array_mut);
            let steps = steps.into_iter().flatten();
            steps.for_each(|step| self.step(step));
        }
    }
}

/// What the id in this field names. Nothing when it is no id.
fn kind(key: &str, value: &Value) -> Option<&'static str> {
    match key {
        "id" | "previous_interaction_id" => Some("interaction"),
        "environment_id" => Some("environment"),
        "environment" if value != "remote" => Some("environment"),
        _ => None,
    }
}

/// Take the unknown fields out of an answer. Gives their names.
fn unknown(answer: &mut Value) -> Vec<String> {
    let mut gone = Vec::new();
    if let Some(fields) = answer.as_object_mut() {
        fields.retain(|key, _| {
            let kept = KEPT.contains(&key.as_str());
            if !kept {
                gone.push(key.clone());
            }
            kept
        });
    }
    gone
}

/// Write a copy of the session in `from` to the new folder `to`. Gives one line for each file.
///
/// # Errors
/// No session, a file that is not JSON, or a folder that is there already.
pub fn strip(from: &Path, to: &Path) -> Result<String, String> {
    let failed = |e: std::io::Error| format!("{}: {e}", to.display());
    let (mut names, mut told) = (Names::default(), String::new());
    fs::create_dir(to).map_err(failed)?;
    let numbers = (1..).take_while(|n| *n == 1 || from.join(format!("{n}-request.json")).exists());
    for number in numbers {
        for kind in ["request", "answer"] {
            let name = format!("{number}-{kind}.json");
            let mut file = json(&from.join(&name))?;
            let gone = match kind {
                "answer" => unknown(&mut file),
                _ => Vec::new(),
            };
            names.file(&mut file);
            fs::write(to.join(&name), format!("{file:#}\n")).map_err(failed)?;
            told += &format!(
                "{name}: {} fields taken out {}\n",
                gone.len(),
                gone.join(" ")
            );
        }
    }
    Ok(told)
}
