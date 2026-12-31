//! The strict reader. The first two answers are printed by Google; the others are made up.

use workout_agent::answer::{Answer, Status, Step};

/// The example "Antigravity Agent", word for word, read on 2026-12-31 from
/// <https://aistudio.google.com/api-reference/interactions-api/create-interaction.md>.
const DONE: &str = include_str!("google-antigravity-agent.txt");

/// The example "Function Calling" of the same page. Its call is not one of ours.
const ASKS: &str = include_str!("google-function-calling.txt");

/// The answer behind the line that names the address.
fn json(file: &str) -> &str {
    file.split_once('\n').expect("two parts").1
}

#[test]
fn the_printed_answers_are_read() {
    let done = Answer::read(json(DONE)).expect("answer");
    assert_eq!(done.status, Status::Completed);
    assert_eq!(done.environment_id.as_deref(), Some("env_abc123"));
    assert_eq!(done.usage.total_tokens, 750);
    assert!(matches!(&done.steps[..], [Step::Text(text)] if text.starts_with("I've summarized")));
    assert!(done.open_calls().is_empty());
    let asks = Answer::read(json(ASKS)).expect("answer");
    assert_eq!(asks.status, Status::RequiresAction);
    let calls = asks.open_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (&*calls[0].id, &*calls[0].name),
        ("gth23981", "get_weather")
    );
    assert_eq!(calls[0].arguments["location"], "Boston, MA");
}

/// Each change is one field of an answer that was read a moment ago.
#[test]
fn one_changed_field_is_red() {
    for (file, from, to) in [
        (DONE, "\"id\"", "\"key\""),
        (DONE, "\"completed\"", "\"complete\""),
        (DONE, "\"steps\"", "\"outputs\""),
        (DONE, "\"total_tokens\": 750", "\"total_tokens\": \"750\""),
        (DONE, "\"text\": \"I've", "\"words\": \"I've"),
        (DONE, "\"type\": \"text\"", "\"kind\": \"text\""),
        (DONE, "\"type\": \"text\"", "\"type\": \"words\""),
        (DONE, "\"type\": \"text\"", "\"type\": 1"),
        (DONE, "\"content\"", "\"contents\""),
        (
            DONE,
            "\"type\": \"model_output\"",
            "\"kind\": \"model_output\"",
        ),
        (ASKS, "\"name\"", "\"function\""),
        (ASKS, "\"arguments\": {", "\"arguments\": 1, \"was\": {"),
    ] {
        let wrong = json(file).replacen(from, to, 1);
        assert_ne!(wrong, json(file), "{from} is not there");
        let fault = Answer::read(&wrong).expect_err(from);
        assert!(fault.starts_with("not an answer: "), "{fault}");
    }
}

/// The reference lists both times, but a real answer of 2026-12-31 had neither. We do not use them.
#[test]
fn an_answer_without_its_times_is_read() {
    let mut answer: serde_json::Value = serde_json::from_str(json(DONE)).expect("JSON");
    let fields = answer.as_object_mut().expect("an object");
    assert!(fields.remove("created").is_some() && fields.remove("updated").is_some());
    assert!(Answer::read(&answer.to_string()).is_ok());
}

/// The item is made up. We have no use for a picture, but the text beside it is read.
#[test]
fn a_picture_beside_the_text_is_no_fault() {
    let with = "\"content\": [{\"type\": \"image\", \"uri\": \"made-up\"},";
    let made_up = json(DONE).replacen("\"content\": [", with, 1);
    assert_ne!(made_up, json(DONE));
    let answer = Answer::read(&made_up).expect("answer");
    assert!(matches!(&answer.steps[..], [Step::Text(text)] if text.starts_with("I've")));
}

/// A made-up answer: the sandbox ran the first call itself, so only the second one is ours.
#[test]
fn a_call_with_a_result_is_not_open() {
    let steps = r#"{"type":"thought"},
        {"type":"function_call","id":"a","name":"write_to_file","arguments":{}},
        {"type":"function_result","call_id":"a","result":"made up"},
        {"type":"function_call","id":"b","name":"workout_show","arguments":{}}"#;
    let (head, tail) = json(ASKS).split_once("\"steps\": [").expect("steps");
    let (_, tail) = tail.split_once("\n  ],").expect("end of steps");
    let made_up = format!("{head}\"steps\": [{steps}],{tail}");
    let answer = Answer::read(&made_up).expect("answer");
    assert_eq!(answer.steps[0], Step::Other("thought".to_string()));
    let ids: Vec<&str> = answer.open_calls().iter().map(|c| &*c.id).collect();
    assert_eq!(ids, ["b"]);
    assert!(Answer::read(&made_up.replace("call_id", "of")).is_err());
}
