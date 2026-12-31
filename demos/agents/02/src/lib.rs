//! The answer of the Interactions API as Rust types. The types are there, three functions are not.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Answer {
    pub id: String,
    pub status: Status,
    pub steps: Vec<Step>,
    pub usage: Usage,
    /// The sandbox. It is there only when the request asked for one.
    pub environment_id: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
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
    pub total_tokens: u64,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    ModelOutput {
        content: Vec<Content>,
    },
    FunctionCall {
        id: String,
        name: String,
    },
    FunctionResult {
        call_id: String,
    },
    /// Every other step: a thought, a search and so on.
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
pub struct Content {
    /// A picture has no text.
    pub text: Option<String>,
}

/// Read the JSON of an answer.
///
/// # Errors
/// A field that is missing or has another type, or an unknown status.
pub fn read(json: &str) -> Result<Answer, String> {
    let _ = json;
    todo!("read the JSON")
}

impl Answer {
    /// What the agent says, from all its `model_output` steps.
    #[must_use]
    pub fn text(&self) -> String {
        todo!("put the texts together")
    }

    /// The names of the calls that wait for us. A call with a result is done.
    #[must_use]
    pub fn open_calls(&self) -> Vec<&str> {
        todo!("find the calls without a result")
    }
}
