//! One answer of the Interactions API, read strictly: what we use must be there and have its type.
//!
//! A field that we do not know is no fault, because the API may grow. A status that we do not know
//! is one, because the loop decides by it.

use serde::Deserialize;
use serde_json::Value;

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

/// What the agent did, in its order.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(try_from = "Value")]
pub enum Step {
    Text(String),
    /// Any other step, by its type.
    Other(String),
}

/// The text items of a `model_output`, put together.
fn text(step: &Value) -> Result<String, String> {
    let items = step["content"].as_array().ok_or("no content")?;
    let texts = items.iter().filter(|item| item["type"] == "text");
    texts
        .map(|item| item["text"].as_str().ok_or("no text".to_string()))
        .collect()
}

impl TryFrom<Value> for Step {
    type Error = String;

    fn try_from(step: Value) -> Result<Self, String> {
        let kind = step["type"].as_str().ok_or("a step without a type")?;
        let fault = |reason: String| format!("{kind}: {reason}");
        match kind {
            "model_output" => text(&step).map(Self::Text).map_err(fault),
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
}
