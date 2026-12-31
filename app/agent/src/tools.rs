//! What the agent may have us run: what is on this list, and nothing else.
//!
//! There is no list of what is forbidden, because it would never be complete. A tool gets its words
//! one by one and calls a function with them: no shell, no command line, no other program.

use crate::answer::Call;
use serde_json::{Map, Value, json};

/// A tool gets the arguments of the call, and the path of the training log.
type Tool = fn(&Map<String, Value>, &str) -> Result<String, String>;

/// So many calls of one round are answered. More is a fault, and none of them runs.
pub const MOST_CALLS: usize = 8;

/// So many signs of what a tool prints go back. Each round is sent as one request, and that has a
/// limit too.
const MOST_SIGNS: usize = 4_000;

const ALLOWED: &[(&str, Tool)] = &[("workout_show", show)];

/// `workout show <exercise>`. The word `show` stands here, so no argument can make it another one.
fn show(arguments: &Map<String, Value>, log: &str) -> Result<String, String> {
    let exercise = match arguments.get("exercise") {
        Some(Value::String(name)) if arguments.len() == 1 => name,
        _ => return Err("give one argument, exercise, as text".to_string()),
    };
    if exercise.is_empty() || exercise.starts_with('-') {
        return Err("an exercise has a name, and no dash in front".to_string());
    }
    let words = ["show", exercise].map(str::to_string);
    workout::run(&words, log).map_err(|fault| fault.text)
}

/// The text, or its beginning and a line that says so.
fn cut(text: String) -> String {
    let all = text.chars().count();
    if all <= MOST_SIGNS {
        return text;
    }
    let start: String = text.chars().take(MOST_SIGNS).collect();
    format!("{start}\n[cut: these are {MOST_SIGNS} of {all} signs]\n")
}

/// The answer to one call, in the form that the API wants back. A call that is not on the list, or
/// that fails, gets an answer too: so the agent knows it, and can go on without it.
#[must_use]
pub fn answer(call: &Call, log: &str) -> Value {
    let tool = ALLOWED.iter().find(|(name, _)| *name == call.name);
    let done = match tool {
        Some((_, tool)) => tool(&call.arguments, log),
        None => Err("This tool is not on the list. Nothing was run.".to_string()),
    };
    let mut answer = json!({"type": "function_result", "name": call.name, "call_id": call.id});
    match done {
        Ok(text) => answer["result"] = json!({"output": cut(text)}),
        Err(text) => {
            answer["result"] = json!({"error": cut(text).trim_end()});
            answer["is_error"] = json!(true);
        }
    }
    answer
}
