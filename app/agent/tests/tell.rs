//! What is printed of an answer. All answers here are made up.

mod made_up;

use made_up::{answer, asks, says};
use serde_json::{Value, json};
use workout_agent::answer::Answer;
use workout_agent::tell::{fields, round};

fn read(answer: &Value) -> Answer {
    Answer::read(&answer.to_string()).expect("answer")
}

#[test]
fn every_kind_of_step_has_its_line() {
    let mut whole = asks("1", "workout_show", &json!({}));
    let steps = whole["steps"].as_array_mut().expect("steps");
    steps.push(json!({"type": "function_result", "call_id": "c"}));
    steps.push(says("2", "Done.")["steps"][0].clone());
    assert_eq!(
        fields(&read(&whole)),
        "status       RequiresAction\nid           1\nenvironment  made-up-box\n\
         step         thought\nstep         function_call: workout_show\n\
         step         function_result\nstep         model_output: Done.\n\
         tokens       90 in, 0 of them cached, 10 out, 0 thinking, 100 in all\n"
    );
    whole["environment_id"] = Value::Null;
    assert!(fields(&read(&whole)).contains("\nenvironment  none\n"));
}

#[test]
fn a_round_shows_what_was_asked_and_what_we_sent() {
    let call = read(&asks("1", "f", &json!({"a": 1})));
    let results = json!([{"result": {"output": "one\ntwo\n"}}, {"result": {"error": "no"}}]);
    let told = "  asks f {\"a\":1}\n  we send one\n  two\n  we send no\n";
    assert_eq!(round(&call, Some(&results)), told);
    let text = read(&says("1", "Hello."));
    let told = "  says Hello.\n  we say more\n";
    assert_eq!(round(&text, Some(&json!("more"))), told);
    assert_eq!(round(&text, None), "  says Hello.\n");
    assert_eq!(round(&read(&answer("1", "failed", &json!([]))), None), "");
}
