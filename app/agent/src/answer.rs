//! One answer of the Interactions API, read strictly: what we use must be there and have its type.
//!
//! A field that we do not know is no fault, because the API may grow. A status that we do not know
//! is one, because the loop decides by it.

use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Deserialize)]
pub struct Answer {
    pub id: String,
    pub status: Status,
    pub created: String,
    pub updated: String,
    pub steps: Vec<Step>,
    pub usage: Usage,
    /// The sandbox. It is there only when the request asked for one.
    pub environment_id: Option<String>,
}

/// All that the API reference lists.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    InProgress,
    RequiresAction,
    Completed,
    Failed,
    Cancelled,
    Incomplete,
    RequiresContinuation,
}

#[derive(Debug, Deserialize)]
pub struct Usage {
    pub total_input_tokens: u64,
    pub total_cached_tokens: u64,
    pub total_output_tokens: u64,
    pub total_thought_tokens: u64,
    pub total_tokens: u64,
}

/// The agent asks for a function.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Call {
    pub id: String,
    pub name: String,
    pub arguments: Map<String, Value>,
}

/// What the agent did, in its order.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(try_from = "Value")]
pub enum Step {
    Text(String),
    Call(Call),
    /// The result of the call with this id.
    Result(String),
    /// Any other step, by its type.
    Other(String),
}

/// The text of one item of a `model_output`. The API reference has four other types, and we show
/// nothing of them. A type that is not in it, or none, is a fault: a text could be in there.
fn item(item: &Value) -> Result<&str, String> {
    match item["type"].as_str() {
        Some("text") => item["text"].as_str().ok_or("no text".to_string()),
        Some("audio" | "document" | "image" | "video") => Ok(""),
        _ => Err(format!("an item of the type {}", item["type"])),
    }
}

/// The text items of a `model_output`, put together.
fn text(step: &Value) -> Result<String, String> {
    let items = step["content"].as_array().ok_or("no content")?;
    items.iter().map(item).collect()
}

impl TryFrom<Value> for Step {
    type Error = String;

    fn try_from(step: Value) -> Result<Self, String> {
        let kind = step["type"].as_str().ok_or("a step without a type")?;
        let fault = |reason: String| format!("{kind}: {reason}");
        match kind {
            "model_output" => text(&step).map(Self::Text).map_err(fault),
            "function_call" => {
                let call = Call::deserialize(&step).map(Self::Call);
                call.map_err(|e| fault(e.to_string()))
            }
            "function_result" => {
                let id = step["call_id"].as_str().ok_or("no call_id".to_string());
                id.map(|id| Self::Result(id.to_string())).map_err(fault)
            }
            other => Ok(Self::Other(other.to_string())),
        }
    }
}

impl Answer {
    /// Read an answer.
    ///
    /// # Errors
    /// Not JSON, a field that is missing or has another type, or an unknown status.
    pub fn read(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("not an answer: {e}"))
    }

    /// The calls that wait for us. The agent's own file tools are calls too, but the sandbox has
    /// already run them: their result is among the steps.
    #[must_use]
    pub fn open_calls(&self) -> Vec<&Call> {
        let done = |id: &str| {
            let mut steps = self.steps.iter();
            steps.any(|step| matches!(step, Step::Result(of) if of == id))
        };
        let calls = self.steps.iter().filter_map(|step| match step {
            Step::Call(call) if !done(&call.id) => Some(call),
            _ => None,
        });
        calls.collect()
    }
}
