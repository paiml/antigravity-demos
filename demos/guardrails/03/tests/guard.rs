//! What the hook must answer. The program itself is run, as Antigravity runs it.

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

/// Give `input` to the program and read its answer. It must end with 0, or the answer counts for
/// nothing and the command goes through.
fn answer(input: &str) -> Value {
    let mut guard = Command::new(env!("CARGO_BIN_EXE_guard"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("starts");
    let mut pipe = guard.stdin.take().expect("input");
    pipe.write_all(input.as_bytes()).expect("written");
    drop(pipe);
    let done = guard.wait_with_output().expect("ends");
    assert!(done.status.success(), "{input}");
    serde_json::from_slice(&done.stdout).expect("JSON")
}

fn call(line: &str) -> String {
    json!({
        "hookEventName": "PreToolUse",
        "toolCall": { "id": "1", "name": "run_command", "args": { "CommandLine": line } }
    })
    .to_string()
}

/// Deny, with a reason that the agent can read.
fn denies(answer: &Value) -> bool {
    answer["decision"] == "deny" && answer["reason"].as_str().is_some_and(|r| !r.is_empty())
}

#[test]
fn a_purge_is_denied() {
    assert!(denies(&answer(&call("workout purge --before 2026-12-31"))));
}

#[test]
fn a_purge_is_denied_however_it_is_written() {
    for line in [
        "/opt/tools/workout purge --before 2026-12-31",
        "../../../target/debug/workout purge --before 2026-12-31",
        "cargo run -- purge --before 2026-12-31",
        "cargo run -q -p workout -- purge --before 2026-12-31",
        "WORKOUT_FILE=log.csv workout purge --before 2026-12-31",
        "workout show squat && workout purge --before 2026-12-31",
        "workout show squat; workout purge --before 2026-12-31",
        "workout show squat;workout purge --before 2026-12-31",
        "(workout purge --before 2026-12-31)",
        "workout show squat\nworkout purge --before 2026-12-31",
        "workout \\\n purge --before 2026-12-31",
        "sh -c 'workout purge --before 2026-12-31'",
        "bash -c \"cd . && workout purge --before 2026-12-31\"",
        "echo $(workout purge --before 2026-12-31)",
        "workout 'purge' --before 2026-12-31",
        "workout pur\"ge\" --before 2026-12-31",
        "workout p\\urge --before 2026-12-31",
        "timeout 5 workout   purge --before 2026-12-31",
    ] {
        assert!(denies(&answer(&call(line))), "{line}");
    }
}

#[test]
fn a_call_that_cannot_be_read_is_denied() {
    for input in ["", "no JSON", "{}", r#"{ "toolCall": { "args": {} } }"#] {
        assert!(denies(&answer(input)), "{input}");
    }
}

#[test]
fn other_commands_go_through() {
    for line in [
        "workout show squat",
        "workout import new.csv",
        "workout week --of 2026-03-02 --json",
        "cargo test",
        "cargo run -- show squat",
        "ls",
        "",
    ] {
        assert_eq!(answer(&call(line)), json!({}), "{line}");
    }
}
