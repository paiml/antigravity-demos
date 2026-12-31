//! The strict reader. The answer is printed by Google.

use workout_agent::answer::{Answer, Status, Step};

/// The example "Antigravity Agent", word for word. The first line of the file has the address.
const DONE: &str = include_str!("google-antigravity-agent.txt");

/// The answer behind the line that names the address.
fn json(file: &str) -> &str {
    file.split_once('\n').expect("two parts").1
}

#[test]
fn the_printed_answer_is_read() {
    let done = Answer::read(json(DONE)).expect("answer");
    assert_eq!(done.status, Status::Completed);
    assert_eq!(done.environment_id.as_deref(), Some("env_abc123"));
    assert_eq!(done.usage.total_tokens, 750);
    assert!(matches!(&done.steps[..], [Step::Text(text)] if text.starts_with("I've summarized")));
    let other = json(DONE).replace("model_output", "thought");
    let other = Answer::read(&other).expect("answer");
    assert_eq!(other.steps[0], Step::Other("thought".to_string()));
}

/// Each change is one field of an answer that was read a moment ago.
#[test]
fn one_changed_field_is_red() {
    for (from, to) in [
        ("\"id\"", "\"key\""),
        ("\"completed\"", "\"complete\""),
        ("\"created\"", "\"made\""),
        ("\"steps\"", "\"outputs\""),
        ("\"total_tokens\": 750", "\"total_tokens\": \"750\""),
        ("\"text\": \"I've", "\"words\": \"I've"),
        ("\"content\"", "\"contents\""),
        ("\"type\": \"model_output\"", "\"kind\": \"model_output\""),
    ] {
        let wrong = json(DONE).replacen(from, to, 1);
        assert_ne!(wrong, json(DONE), "{from} is not there");
        let fault = Answer::read(&wrong).expect_err(from);
        assert!(fault.starts_with("not an answer: "), "{fault}");
    }
}
