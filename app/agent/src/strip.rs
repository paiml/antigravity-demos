//! Take out of a stored session what belongs to an account: real ids, signatures, and each field of
//! an answer that we do not know. The same id gets the same new name in every file.

use crate::store::{folder, json};
use serde_json::Value;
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

    /// Rename in all that is in `value`. A field `id` there is a `here`; without a `here` it is data
    /// of a tool and stays.
    fn walk(&mut self, value: &mut Value, here: Option<&'static str>) {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| self.walk(item, here)),
            Value::Object(fields) => {
                for (key, value) in fields {
                    self.field(key, value, here);
                }
            }
            _ => {}
        }
    }

    fn field(&mut self, key: &str, value: &mut Value, here: Option<&'static str>) {
        if key.to_ascii_lowercase().ends_with("signature") {
            *value = Value::from("removed");
        } else if let (Some(id), Some(kind)) = (value.as_str(), kind(key, value, here)) {
            *value = Value::from(self.of(kind, id));
        } else {
            self.walk(value, inside(key, here));
        }
    }
}

/// The fields with an id, and what it names. An `id` names what it stands in.
const IDS: [(&str, &str); 4] = [
    ("call_id", "call"),
    ("environment", "environment"),
    ("environment_id", "environment"),
    ("previous_interaction_id", "interaction"),
];

/// What the id in this field names. Nothing when it is no id, such as the environment `remote`.
fn kind(key: &str, value: &Value, here: Option<&'static str>) -> Option<&'static str> {
    if key == "id" {
        return here;
    }
    let mut ids = IDS.iter().filter(|_| value != "remote");
    here.and(ids.find(|(name, _)| *name == key).map(|(_, kind)| *kind))
}

/// What a field `id` names one level deeper, behind `key`.
fn inside(key: &str, here: Option<&'static str>) -> Option<&'static str> {
    match key {
        "arguments" | "result" => None,
        "environment" => here.and(Some("environment")),
        _ if here == Some("environment") => here,
        _ => here.and(Some("call")),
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
/// No session, a file that is not JSON, or a folder that is there already. Then nothing is written.
pub fn strip(from: &Path, to: &Path) -> Result<String, String> {
    let (mut names, mut told, mut files) = (Names::default(), String::new(), Vec::new());
    let numbers = (1..).take_while(|n| *n == 1 || from.join(format!("{n}-request.json")).exists());
    for name in numbers.flat_map(|n| [format!("{n}-request.json"), format!("{n}-answer.json")]) {
        let mut file = json(&from.join(&name))?;
        let gone = match name.ends_with("answer.json") {
            true => unknown(&mut file),
            false => Vec::new(),
        };
        names.walk(&mut file, Some("interaction"));
        let (many, gone) = (gone.len(), gone.join(" "));
        told += &format!("{name}: {many} fields taken out {gone}\n");
        files.push((name, format!("{file:#}\n")));
    }
    folder(to, &files).map(|()| told)
}
