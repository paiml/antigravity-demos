//! Made-up answers for the tests. None of them is recorded.

use serde_json::{Value, json};

/// A made-up answer in the sandbox `made-up-box`.
pub fn answer(id: &str, status: &str, steps: &Value) -> Value {
    let usage = json!({"total_input_tokens": 90, "total_cached_tokens": 0, "total_output_tokens": 10,
        "total_thought_tokens": 0, "total_tokens": 100});
    json!({"id": id, "status": status, "created": "", "updated": "", "steps": steps,
        "usage": usage, "environment_id": "made-up-box"})
}

pub fn asks(id: &str, name: &str, arguments: &Value) -> Value {
    let call = json!({"type": "function_call", "id": "c", "name": name, "arguments": arguments});
    answer(id, "requires_action", &json!([{"type": "thought"}, call]))
}

pub fn says(id: &str, text: &str) -> Value {
    let content = json!([{"type": "text", "text": text}]);
    answer(
        id,
        "completed",
        &json!([{"type": "model_output", "content": content}]),
    )
}
