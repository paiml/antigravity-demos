//! A tool: a name, what it is for, what goes in, and the function behind it.

use serde_json::{Value, json};

/// Gets the arguments. The error is for the agent: it says what to send instead.
type Call = Box<dyn Fn(&Value) -> Result<String, String>>;

pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    /// The one argument: its name, and its schema.
    pub input: (&'static str, Value),
    /// Whether it deletes data. If not, it only reads.
    pub deletes: bool,
    pub call: Call,
}

impl Tool {
    /// The entry in the list of tools.
    #[must_use]
    pub fn describe(&self) -> Value {
        let (name, schema) = &self.input;
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": {"type": "object", "properties": {*name: schema},
                "required": [name], "additionalProperties": false},
            "annotations": {"readOnlyHint": !self.deletes, "destructiveHint": self.deletes},
        })
    }
}

/// The one argument that a tool takes. One that is missing or not known is an error, and so is
/// anything that is no text. `example` is a value that would do.
///
/// # Errors
/// What was wrong, and what to send.
pub fn one<'a>(arguments: &'a Value, name: &str, example: &str) -> Result<&'a str, String> {
    let send = format!("send exactly {}", json!({name: example}));
    let sent = arguments
        .as_object()
        .ok_or_else(|| format!("no arguments: {send}"))?;
    if let Some(other) = sent.keys().find(|key| *key != name) {
        return Err(format!("unknown argument {other:?}: {send}"));
    }
    sent.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{name} must be one text: {send}"))
}
