//! `workout mcp`: what an agent gets from the tools, and what it cannot do with them.

use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const LOG: &str = "\
2026-03-02;squat;5;5;80
2026-03-04;bench-press;3;8;135lb
2026-03-05;squat;5;5;82.5
";

/// A folder of its own for each test, with `LOG` as the data file.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mcp")
        .join(name);
    fs::create_dir_all(&dir).expect("folder");
    fs::write(dir.join("workouts.csv"), LOG).expect("log");
    dir
}

fn workout(dir: &Path, words: &[&str], input: &[u8]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_workout"));
    command
        .args(words)
        .current_dir(dir)
        .env_remove("WORKOUT_FILE");
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("starts");
    child
        .stdin
        .take()
        .expect("input")
        .write_all(input)
        .expect("sent");
    child.wait_with_output().expect("ends with its input")
}

/// Send one request to `workout mcp` in `dir`, and take the result.
fn ask(dir: &Path, method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {}});
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let out = workout(dir, &["mcp"], format!("{line}\n").as_bytes());
    assert!(out.status.success());
    let mut answer: Value = serde_json::from_slice(&out.stdout).expect("one line of JSON");
    answer["result"].take()
}

/// Use a tool: whether it refused, and its text.
fn call(dir: &Path, tool: &str, arguments: &Value) -> (bool, String) {
    let result = ask(
        dir,
        "tools/call",
        json!({"name": tool, "arguments": arguments}),
    );
    let text = result["content"][0]["text"].as_str().expect("text");
    (result["isError"] == true, text.to_string())
}

#[test]
fn it_offers_show_and_purge_and_no_more() {
    let result = ask(&folder("list"), "tools/list", json!({}));
    let tools = result["tools"].as_array().expect("a list");
    let each = |t: &Value| {
        (
            t["name"].clone(),
            t["annotations"]["destructiveHint"].clone(),
        )
    };
    let names: Vec<_> = tools.iter().map(each).collect();
    assert_eq!(
        names,
        [(json!("show"), json!(false)), (json!("purge"), json!(true))]
    );
}

#[test]
fn show_says_what_the_command_line_says() {
    let dir = folder("show");
    let line = workout(&dir, &["show", "squat"], b"").stdout;
    let text = String::from_utf8(line).expect("text");
    assert!(text.ends_with("2 sessions\n"), "{text}");
    assert_eq!(
        call(&dir, "show", &json!({"exercise": "squat"})),
        (false, text)
    );
}

#[test]
fn purge_deletes_what_is_older() {
    let dir = folder("purge");
    let said = call(&dir, "purge", &json!({"before": "2026-03-05"}));
    assert_eq!(said, (false, "purged 2, kept 1\n".to_string()));
    let log = fs::read_to_string(dir.join("workouts.csv")).expect("log");
    assert_eq!(log, "2026-03-05;squat;5;5;82.5\n");
}

#[test]
fn a_wrong_call_changes_nothing_and_says_what_to_send() {
    let dir = folder("wrong");
    let send = "send exactly {\"before\":\"2026-03-05\"}";
    for (tool, arguments, says) in [
        ("purge", json!({}), send),
        (
            "purge",
            json!({"before": ["2026-03-05", "2026-03-09"]}),
            send,
        ),
        (
            "purge",
            json!({"before": "2026-03-05", "file": "other.csv"}),
            send,
        ),
        (
            "purge",
            json!({"before": "other.csv"}),
            "bad date: other.csv: write a date like 2026-03-05",
        ),
        (
            "show",
            json!({"exercise": "Squat"}),
            "bad exercise: Squat: write an exercise like",
        ),
        (
            "show",
            json!({"exercise": "../log"}),
            "write an exercise like bench-press",
        ),
    ] {
        let (refused, text) = call(&dir, tool, &arguments);
        assert!(refused && text.contains(says), "{arguments}: {text}");
        assert_eq!(
            fs::read_to_string(dir.join("workouts.csv")).expect("log"),
            LOG
        );
    }
}

#[test]
fn a_server_that_cannot_work_says_why() {
    let dir = folder("none");
    fs::remove_file(dir.join("workouts.csv")).expect("removed");
    let (refused, text) = call(&dir, "show", &json!({"exercise": "squat"}));
    assert!(
        refused && text.starts_with("no data file where this"),
        "{text}"
    );
    for (words, input, code) in [(&["mcp", "x"][..], &b""[..], 2), (&["mcp"], b"\xff\n", 1)] {
        let out = workout(&dir, words, input);
        assert_eq!(out.status.code(), Some(code));
        assert!(!out.stderr.is_empty());
    }
}

/// What `purge` says about a data file with this text, and the text after it.
fn purge_of(name: &str, text: &str, before: &str) -> ((bool, String), String) {
    let file = folder(name).join("workouts.csv");
    fs::write(&file, text).expect("log");
    let said = call(
        file.parent().expect("folder"),
        "purge",
        &json!({"before": before}),
    );
    (said, fs::read_to_string(file).expect("log"))
}

#[test]
fn a_purge_of_nothing_does_not_write_the_file() {
    let log = LOG.trim_end();
    let (said, after) = purge_of("nothing", log, "2026-03-02");
    assert_eq!(said, (false, "purged 0, kept 3\n".to_string()));
    assert_eq!(after, log);
}

/// The server has no guard of its own against one far date: that the person named it is for the
/// client to ask.
#[test]
fn one_far_date_empties_the_log() {
    let (said, after) = purge_of("all", LOG, "2099-12-31");
    assert_eq!(said, (false, "purged 3, kept 0\n".to_string()));
    assert_eq!(after, "");
}

#[test]
fn a_fault_of_the_data_has_no_hint_and_no_path() {
    let (said, after) = purge_of("bad", "no log\n", "2026-03-02");
    assert!(
        said.0 && said.1.starts_with("the data file: "),
        "{}",
        said.1
    );
    assert!(!said.1.contains("write a date"), "{}", said.1);
    assert_eq!(after, "no log\n");
}
