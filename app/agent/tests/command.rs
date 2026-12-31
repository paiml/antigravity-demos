//! The program itself, on Google's printed answers and a made-up session. It never reaches the
//! network: `tests/no-network/curl` stands in for curl.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Run the program in `dir`, with a made-up key or none. Gives its exit code and what it printed.
fn run(dir: &Path, words: &[&str], key: &str) -> (Option<i32>, String) {
    let stand_in = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/no-network");
    let path = format!("{stand_in}:{}", std::env::var("PATH").expect("PATH"));
    let mut program = Command::new(env!("CARGO_BIN_EXE_workout-agent"));
    program
        .args(words)
        .current_dir(dir)
        .env("PATH", path)
        .env("GEMINI_API_KEY", key);
    let done = program
        .env("WORKOUT_FILE", "log.csv")
        .output()
        .expect("program");
    let text = [done.stdout, done.stderr].concat();
    (done.status.code(), String::from_utf8(text).expect("text"))
}

/// A folder with Google's two answers and, in `talk`, a made-up session of one call.
fn place(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("command-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("talk")).expect("folder");
    let write = |name: &str, text: &str| fs::write(dir.join(name), text).expect("file");
    let done = include_str!("google-antigravity-agent.txt");
    let done = done.split_once('\n').expect("two parts").1;
    let asks = include_str!("google-function-calling.txt");
    let asks = asks.split_once('\n').expect("two parts").1;
    let more = r#""steps": [{"type": "function_result", "call_id": "a"}, {"type": "thought"},"#;
    write("done.json", done);
    write("asks.json", &asks.replace("\"steps\": [", more));
    write("request.json", "{\"input\": \"made up\"}");
    write("talk/1-request.json", "{\"input\": \"made up\"}");
    write("talk/1-answer.json", done);
    dir
}

#[test]
fn an_answer_is_shown_field_by_field() {
    let dir = place("read");
    let (code, text) = run(&dir, &["read", "done.json"], "");
    assert_eq!(code, Some(0), "{text}");
    for line in [
        "status       Completed\n",
        "environment  env_abc123\n",
        "step         model_output: I've summarized the top 5",
        "tokens       50 in, 0 of them cached, 500 out, 200 thinking, 750 in all\n",
    ] {
        assert!(text.contains(line), "{text}");
    }
    let (_, text) = run(&dir, &["read", "asks.json"], "");
    let steps = "environment  none\nstep         function_result\nstep         thought\n\
                 step         function_call: get_weather\n";
    assert!(text.contains(steps), "{text}");
    assert_eq!(run(&dir, &["read", "none.json"], "").0, Some(1));
}

#[test]
fn a_stored_talk_runs_again() {
    let dir = place("replay");
    let words = ["replay", "request.json", "talk"];
    let (code, text) = run(&dir, &words, "");
    assert_eq!(code, Some(0), "{text}");
    assert!(
        text.starts_with("round 1: Completed, 750 tokens\n  says I've"),
        "{text}"
    );
    let then = [&words[..], &["--then", "more"]].concat();
    let (code, text) = run(&dir, &then, "");
    assert!(
        code == Some(1) && text.contains("2-request.json: "),
        "{text}"
    );
    let (_, text) = run(&dir, &["strip", "talk", "clean"], "");
    assert!(
        text.ends_with("1-answer.json: 0 fields taken out \n"),
        "{text}"
    );
}

#[test]
fn a_live_run_keeps_the_key_for_curl_alone() {
    let dir = place("key");
    let words = ["live", "request.json", "new", "--then", "more"];
    let (code, text) = run(&dir, &words, "made-up");
    assert_eq!(code, Some(0), "{text}");
    assert!(text.starts_with("round 1: Completed"), "{text}");
    let kept = |name: &str| fs::read_to_string(dir.join(name)).expect(name);
    assert_eq!(kept("new/1-answer.json"), kept("done.json"));
    assert!(!kept("new/1-request.json").contains("made-up"));
    let got = kept("curl.txt");
    assert!(got.contains("\nheader = \"x-goog-api-key: made-up\"\n"));
    assert!(got.contains("\nproto = \"=https\"\n"));
    assert!(!got.contains("GEMINI_API_KEY"), "{got}");
    assert!(kept("new/2-request.json").contains("more"));
    let words = [
        "live",
        "request.json",
        "long",
        "--then",
        &"x".repeat(90_000),
    ];
    let (_, text) = run(&dir, &words, "made-up");
    assert!(
        text.ends_with("\nround 1: the request is too long\n"),
        "{text}"
    );
    assert!(!text.contains("we say") && !dir.join("long/2-request.json").exists());
}

#[test]
fn a_live_run_needs_a_key_a_new_folder_and_a_request() {
    let dir = place("live");
    let live = |request, to, key| run(&dir, &["live", request, to], key).1;
    let text = live("request.json", "new", "");
    assert_eq!(text, "RED GEMINI_API_KEY is empty or not a key\n");
    assert!(live("request.json", "talk", "made-up").starts_with("RED talk: "));
    assert!(live("none.json", "new", "made-up").starts_with("RED none.json: "));
    fs::write(dir.join("list.json"), "[]").expect("file");
    assert!(live("list.json", "new", "made-up").ends_with("not a JSON object\n"));
    let long = format!("{{\"input\": \"{}\"}}", "x".repeat(90_000));
    fs::write(dir.join("long.json"), long).expect("file");
    let text = live("long.json", "new", "made-up");
    assert_eq!(text, "RED the request is too long\n");
    for words in [
        &[][..],
        &["read"],
        &["live", "request.json", "new", "--than", "a"],
        &["replay", "request.json", "talk", "--than", "a"],
    ] {
        let (code, text) = run(&dir, words, "");
        assert!(code == Some(1) && text.starts_with("RED usage:"), "{text}");
    }
    assert!(!dir.join("new").exists() && !dir.join("curl.txt").exists());
}

#[test]
fn no_variable_is_needed_to_read_an_answer() {
    let dir = place("bare");
    let mut program = Command::new(env!("CARGO_BIN_EXE_workout-agent"));
    program.args(["read", "done.json"]).current_dir(&dir);
    program
        .env_remove("WORKOUT_FILE")
        .env_remove("GEMINI_API_KEY");
    let done = program.output().expect("program");
    assert_eq!(done.status.code(), Some(0));
    assert_eq!(
        done.stdout,
        run(&dir, &["read", "done.json"], "").1.into_bytes()
    );
}
