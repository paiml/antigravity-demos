use serde_json::{Value, json};
use std::fs;
use std::path::Path;

/// A made-up run, in the form that Google's documents give.
fn run() -> Value {
    json!({
        "conversation_id": "made-up", "status": "SUCCESS", "response": "made up",
        "duration_seconds": 1.5, "num_turns": 1, "usage": {"total_tokens": 1},
    })
}

/// The folder of one test, with the run in it.
fn check(name: &str, run: &str, words: &[&str]) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("answer-{name}"));
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("run.json"), run).expect("run");
    checks::run(&root, words)
}

const ENDED: [&str; 2] = ["ended", "run.json"];

#[test]
fn a_run_that_ended_passes_and_a_made_up_one_says_so() {
    let mut run = run();
    let said = "ok ended (made up, no answer of an agent)";
    assert_eq!(check("made", &run.to_string(), &ENDED), Ok(said.into()));
    run["conversation_id"] = json!("another");
    run["denied_actions"] = json!([]);
    let run = run.to_string();
    assert_eq!(check("real", &run, &ENDED), Ok("ok ended".into()));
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
        let red = check("end", &run.to_string(), &ENDED).expect_err(name);
        assert!(red.starts_with(&format!("{name}: ")), "{red}");
    }
    let red = check("end", "{}", &ENDED).expect_err("empty");
    assert_eq!(red.matches(": missing").count(), 6, "{red}");
}

#[test]
fn no_json_and_no_file_are_red() {
    assert!(check("none", "Sure! {}", &ENDED).is_err());
    assert!(check("none", "{}", &["ended", "lost.json"]).is_err());
}
