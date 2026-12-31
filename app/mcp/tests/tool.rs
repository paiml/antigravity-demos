//! How a tool is described, and what a wrong argument is told.

use serde_json::json;
use workout_mcp::{Tool, one};

#[test]
fn a_tool_is_a_name_a_purpose_an_input_and_a_hint() {
    let tool = Tool {
        name: "echo",
        description: "Say it again.",
        input: ("text", json!({"type": "string"})),
        deletes: false,
        call: Box::new(|sent| one(sent, "text", "hello").map(str::to_string)),
    };
    assert_eq!(
        tool.describe(),
        json!({"name": "echo", "description": "Say it again.",
            "inputSchema": {"type": "object", "properties": {"text": {"type": "string"}},
                "required": ["text"], "additionalProperties": false},
            "annotations": {"readOnlyHint": true, "destructiveHint": false}})
    );
    assert_eq!((tool.call)(&json!({"text": "hi"})), Ok("hi".to_string()));
}

#[test]
fn a_wrong_argument_is_told_what_to_send() {
    for (sent, says) in [
        (json!({}), "text must be one text"),
        (json!({"text": ["a", "b"]}), "text must be one text"),
        (
            json!({"text": "a", "file": "x"}),
            "unknown argument \"file\"",
        ),
        (json!(null), "no arguments"),
    ] {
        let says = format!("{says}: send exactly {{\"text\":\"hello\"}}");
        assert_eq!(one(&sent, "text", "hello"), Err(says));
    }
}
