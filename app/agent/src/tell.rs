//! What a person reads: one answer field by field, or one round of the loop.

use crate::answer::{Answer, Step};
use serde_json::{Value, json};

/// One answer, field by field.
#[must_use]
pub fn fields(answer: &Answer) -> String {
    let sandbox = answer.environment_id.as_deref().unwrap_or("none");
    let mut lines = format!(
        "status       {:?}\nid           {}\n",
        answer.status, answer.id
    );
    lines += &format!("environment  {sandbox}\n");
    for step in &answer.steps {
        let line = match step {
            Step::Text(text) => format!("model_output: {text}"),
            Step::Call(call) => format!("function_call: {}", call.name),
            Step::Result(_) => "function_result".to_string(),
            Step::Other(kind) => kind.clone(),
        };
        lines += &format!("step         {line}\n");
    }
    let usage = &answer.usage;
    let (input, cached) = (usage.total_input_tokens, usage.total_cached_tokens);
    let (output, thought) = (usage.total_output_tokens, usage.total_thought_tokens);
    lines += &format!("tokens       {input} in, {cached} of them cached, {output} out, ");
    lines + &format!("{thought} thinking, {} in all\n", usage.total_tokens)
}

/// The text of one result that we send: what the tool printed, or why there is nothing.
fn sent(result: &Value) -> String {
    let result = &result["result"];
    let text = result["output"].as_str().or(result["error"].as_str());
    format!("we send {}\n", text.unwrap_or_default().trim_end())
}

/// One round: the calls and the text of the agent, then what we send back.
#[must_use]
pub fn round(answer: &Answer, input: Option<&Value>) -> String {
    let mut lines = String::new();
    for step in &answer.steps {
        lines += &match step {
            Step::Call(call) => format!("asks {} {}\n", call.name, json!(call.arguments)),
            Step::Text(text) => format!("says {text}\n"),
            Step::Result(_) | Step::Other(_) => String::new(),
        };
    }
    lines += &match input {
        Some(Value::String(text)) => format!("we say {text}\n"),
        Some(results) => results.as_array().into_iter().flatten().map(sent).collect(),
        None => String::new(),
    };
    lines.lines().map(|line| format!("  {line}\n")).collect()
}
