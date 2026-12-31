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
    run["error"] = Value::Null;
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
fn large_numbers_and_every_made_up_id_are_seen() {
    let mut run = run();
    run["conversation_id"] = json!("made-up-1");
    run["structured_output"] = json!(9_007_199_254_740_993_u64);
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("answer-large");
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("run.json"), run.to_string()).expect("run");
    let look = |right: &str| {
        fs::write(root.join("right.json"), right).expect("right");
        checks::run(&root, &ANSWER)
    };
    assert!(look("9007199254740993").is_ok_and(|said| said.contains("made up")));
    assert!(look("9007199254740992").is_err());
}

#[test]
fn a_run_that_did_not_end_well_is_red() {
    for (name, value) in [
        ("status", json!("ERROR")),
        ("error", json!("no login")),
        ("error", json!([])),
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

#[test]
fn another_last_line_is_red() {
    let week = "week 2026-03-09 to 2026-03-15\n2 sessions, 80.0 kg moved\n";
    let look = |answer: &str| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("answer-last");
        fs::create_dir_all(&root).expect("folder");
        fs::write(root.join("said.txt"), answer).expect("answer");
        fs::write(root.join("week.txt"), week).expect("week");
        checks::run(&root, &["last", "said.txt", "week.txt"])
    };
    let right = "ok last line: 2 sessions, 80.0 kg moved";
    assert_eq!(
        look("A good week.\n\n2 sessions, 80.0 kg moved\n\n"),
        Ok(right.into())
    );
    for wrong in [
        "2 sessions, 81.0 kg moved",
        "2 sessions, 80.0 kg moved\nWell done!",
        "\n",
        "",
    ] {
        assert!(look(wrong).is_err(), "{wrong}");
    }
    assert!(checks::run(Path::new("."), &["last", "lost.txt", "lost.txt"]).is_err());
}

#[test]
fn a_row_for_each_line_or_red() {
    let look = |answer: Value| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("answer-rows");
        fs::create_dir_all(&root).expect("folder");
        fs::write(root.join("diary.txt"), "squats\nbench\n").expect("diary");
        let mut run = run();
        run["structured_output"] = answer;
        fs::write(root.join("run.json"), run.to_string()).expect("run");
        checks::run(&root, &["rows", "run.json", "diary.txt"])
    };
    assert_eq!(look(json!({"rows": ["a", "b"]})), Ok("a\nb".into()));
    for (wrong, reason) in [
        (json!({"rows": ["a"]}), "1 rows for 2 lines"),
        (json!({"rows": ["a\nb", "c"]}), "not one line"),
        (json!({"rows": ["", "c"]}), "not one line"),
        (json!({"rows": [" ", "c"]}), "not one line"),
        (json!({"rows": ["a\n", "c"]}), "not one line"),
        (json!({"rows": ["a\r\n", "c"]}), "not one line"),
        (json!({"rows": ["\n", "c"]}), "not one line"),
        (json!({"rows": ["\r\n", "c"]}), "not one line"),
        (json!({"rows": ["a\rb", "c"]}), "not one line"),
        (
            json!({"rows": ["a", "b"], "x": 1}),
            "structured_output.x: not known",
        ),
        (json!({"rows": [1, "c"]}), "not one line"),
        (json!({}), "structured_output.rows: missing"),
        (json!([]), "structured_output: missing"),
    ] {
        let red = look(wrong).expect_err(reason);
        assert!(red.starts_with(reason), "{red}");
    }
    let mut none = run();
    none["structured_output"] = json!({"rows": []});
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("answer-empty");
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("empty.txt"), "").expect("diary");
    fs::write(root.join("run.json"), none.to_string()).expect("run");
    let red = checks::run(&root, &["rows", "run.json", "empty.txt"]);
    assert_eq!(red, Err("0 rows for 0 lines of the diary".into()));
    let words = ["rows", "run.json", "lost.txt"];
    assert!(check("rows", &run().to_string(), &words).is_err());
    let red = check("rows", "{}", &["rows", "run.json", "right.json"]);
    assert!(
        red.expect_err("empty")
            .starts_with("conversation_id: missing")
    );
}
