use serde_json::{Value, json};
use std::fs;
use std::path::Path;

/// A made-up run, in the form that Google's documents give.
fn run() -> Value {
    json!({
        "conversation_id": "made-up", "status": "SUCCESS", "response": "made up",
        "duration_seconds": 1.5, "num_turns": 1, "usage": {"total_tokens": 1},
        "structured_output": {"count": 2, "total_kg": 80, "sessions": [{"sets": 5}, {"sets": 3}]},
    })
}

fn right() -> Value {
    json!({"count": 2, "total_kg": 80.0, "sessions": [{"sets": 5}, {"sets": 3}]})
}

/// The folder of one test, with the run in it.
fn check(name: &str, run: &str, words: &[&str]) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("answer-{name}"));
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("run.json"), run).expect("run");
    fs::write(root.join("right.json"), right().to_string()).expect("right");
    checks::run(&root, words)
}

const ANSWER: [&str; 3] = ["answer", "run.json", "right.json"];
const ENDED: [&str; 2] = ["ended", "run.json"];

#[test]
fn a_right_answer_passes_and_a_made_up_one_says_so() {
    let mut run = run();
    let said = "ok answer (made up, no answer of an agent)";
    assert_eq!(check("made", &run.to_string(), &ANSWER), Ok(said.into()));
    run["conversation_id"] = json!("another");
    run["denied_actions"] = json!([]);
    let run = run.to_string();
    assert_eq!(check("real", &run, &ANSWER), Ok("ok answer".into()));
    assert_eq!(check("real", &run, &ENDED), Ok("ok ended".into()));
}

#[test]
fn every_wrong_field_is_named() {
    let mut run = run();
    run["structured_output"] =
        json!({"total_kg": 81, "sessions": [{"sets": 5}, {"sets": 4}], "x": 1});
    let red = check("fields", &run.to_string(), &ANSWER).expect_err("wrong");
    let faults = [
        "answer.count: missing",
        "answer.sessions[1].sets: 4, not 3",
        "answer.total_kg: 81, not 80.0",
        "answer.x: not known",
    ];
    assert_eq!(red, faults.join("\n    "));
    run["structured_output"] = json!({"count": 2, "total_kg": "80", "sessions": []});
    let red = check("fields", &run.to_string(), &ANSWER).expect_err("wrong");
    assert!(red.contains("answer.sessions: [], not [") && red.contains("\"80\", not 80.0"));
}

#[test]
fn a_run_that_did_not_end_well_is_red() {
    for (name, value) in [
        ("status", json!("ERROR")),
        ("error", json!("no login")),
        ("finished_reason", json!("print_timeout")),
        ("denied_actions", json!(["command(cargo)"])),
        ("num_turns", json!("one")),
    ] {
        let mut run = run();
        run[name] = value;
        for words in [&ANSWER[..], &ENDED[..]] {
            let red = check("end", &run.to_string(), words).expect_err(name);
            assert!(red.starts_with(&format!("{name}: ")), "{red}");
        }
    }
    let red = check("end", "{}", &ANSWER).expect_err("empty");
    assert_eq!(red.matches(": missing").count(), 7, "{red}");
}

#[test]
fn no_json_and_no_file_are_red() {
    assert!(check("none", "Sure! {}", &ENDED).is_err());
    assert!(check("none", "{}", &["ended", "lost.json"]).is_err());
    assert!(check("none", "{}", &["answer", "run.json", "lost.json"]).is_err());
}
