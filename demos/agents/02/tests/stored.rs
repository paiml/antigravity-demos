//! The client on two answers that Google prints in its documentation, word for word. They are not
//! recorded by us. The first line of each file has the address and the day.

use client::{Status, read};

const DONE: &str = include_str!("../../../../app/agent/tests/google-antigravity-agent.txt");
const ASKS: &str = include_str!("../../../../app/agent/tests/google-function-calling.txt");

/// The answer behind the line with the address.
fn json(file: &str) -> &str {
    file.split_once('\n').expect("two parts").1
}

#[test]
fn a_finished_answer_has_a_text_and_a_sandbox() {
    let answer = read(json(DONE)).expect("answer");
    assert_eq!(answer.status, Status::Completed);
    assert_eq!(answer.environment_id.as_deref(), Some("env_abc123"));
    assert_eq!(answer.usage.total_tokens, 750);
    assert!(answer.text().ends_with("/workspace/summary.md."));
    assert!(answer.open_calls().is_empty());
}

#[test]
fn an_answer_that_waits_for_us_names_the_call() {
    let answer = read(json(ASKS)).expect("answer");
    assert_eq!(answer.status, Status::RequiresAction);
    assert_eq!(answer.open_calls(), ["get_weather"]);
}

/// The result behind the call is made up: with it, the same call is done.
#[test]
fn a_call_with_a_result_is_done() {
    let call = "\"id\": \"gth23981\"\n    }";
    let result = r#", {"type": "function_result", "call_id": "gth23981"}"#;
    let made_up = json(ASKS).replace(call, &format!("{call}{result}"));
    let answer = read(&made_up).expect("answer");
    assert!(answer.open_calls().is_empty());
}

#[test]
fn an_answer_without_an_id_is_refused() {
    assert!(read(&json(DONE).replace("\"id\"", "\"key\"")).is_err());
}
