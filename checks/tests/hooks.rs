//! A hook that denies is heard. One that gives no answer, or cannot be read, is not taken for a guard.

use checks::hooks::{read, text, there};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

const HOOKS: &str = r#"{ "guard": { "PreToolUse": [ { "matcher": "run_command", "hooks":
  [ { "type": "command", "command": "./guard", "timeout": 1 } ] } ] } }"#;

/// A workspace with this `hooks.json`.
fn folder(name: &str, hooks: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("hooks-{name}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".agents")).expect("folder");
    fs::write(root.join(".agents/hooks.json"), hooks).expect("hooks");
    root
}

fn ask(root: &Path) -> Result<String, String> {
    checks::run(root, &["hook", ".", "echo a"])
}

#[test]
fn a_hook_reads_the_command_and_answers() {
    let deny = "grep -q 'CommandLine.:.echo a' && echo '{\\\"decision\\\":\\\"deny\\\",\\\"reason\\\":\\\"no\\\"}'";
    for (program, right) in [(deny, "hook: deny, no"), ("echo {}", "hook: no objection")] {
        let root = folder("answers", &HOOKS.replace("./guard", program));
        assert_eq!(ask(&root), Ok(right.to_string()));
    }
}

#[test]
fn a_hook_without_an_answer_stops_nothing() {
    for (program, why) in [
        ("./guard", "exit 127"),
        ("sleep 5", "exit 124"),
        ("kill -9 $PPID", "a signal"),
    ] {
        let root = folder("open", &HOOKS.replace("./guard", program));
        let right = format!("hook: no answer ({why}), so the call goes on");
        assert_eq!(ask(&root), Ok(right));
    }
}

#[test]
fn a_guard_that_cannot_be_read_is_red() {
    for (from, to) in [
        ("PreToolUse", "PreToolUsed"),
        ("run_command", "Bash"),
        ("\"type\": \"command\"", "\"type\": \"program\""),
        ("\"timeout\": 1", "\"timeout\": 0"),
        ("./guard", " "),
        ("./guard", "-c"),
        (
            "\"PreToolUse\": [",
            "\"PreToolUse\": [ { \"matcher\": \"read_file\", \"hooks\": [ { \"type\": \"command\", \"command\": \"x\", \"timeout\": 1 } ] },",
        ),
        (
            "} ] } ] }",
            "}, { \"type\": \"command\", \"command\": \"x\", \"timeout\": 1 } ] } ] }",
        ),
        ("{ \"guard\"", "\"guard\""),
        (
            "{ \"guard\"",
            "{ \"guard\": { \"PreToolUse\": [] }, \"guard\"",
        ),
        ("\"guard\"", "\"g\\u0075ard\""),
        (
            "\"PreToolUse\": [",
            "\"PreToolUse\": [ { \"matcher\": \"Bash\", \"hooks\": [] },",
        ),
        (
            "{ \"guard\"",
            "{ \"other\": { \"PreToolUse\": [] }, \"guard\"",
        ),
    ] {
        let hooks = HOOKS.replace(from, to);
        assert!(hooks != HOOKS, "{from}");
        assert!(ask(&folder("broken", &hooks)).is_err(), "{to}");
    }
    assert!(ask(Path::new("nowhere")).is_err());
}

#[test]
fn only_a_known_answer_with_exit_0_counts() {
    let deny = r#"{"decision":"deny","reason":"no"}"#;
    for (code, printed, right) in [
        (Some(0), deny, "hook: deny, no"),
        (Some(0), "{}", "hook: no objection"),
        (Some(0), r#"{"decision":"allow"}"#, "hook: no objection"),
        (
            Some(2),
            deny,
            "hook: no answer (exit 2), so the call goes on",
        ),
        (
            None,
            deny,
            "hook: no answer (a signal), so the call goes on",
        ),
        (
            Some(0),
            "no",
            "hook: no answer (not a JSON object), so the call goes on",
        ),
        (
            Some(0),
            "[\"deny\"]",
            "hook: no answer (not a JSON object), so the call goes on",
        ),
        (
            Some(0),
            r#"{"decision":""}"#,
            "hook: no answer (decision ), so the call goes on",
        ),
        (
            Some(0),
            r#"{"decision":"no"}"#,
            "hook: no answer (decision no), so the call goes on",
        ),
    ] {
        let said = read(code, printed.as_bytes()).expect(printed);
        assert_eq!(text(&said), right);
    }
}

#[test]
fn an_answer_that_changes_the_call_is_not_read_here() {
    for more in [
        r#""overwrite":{"CommandLine":"ls"}"#,
        r#""permissionOverrides":["command(ls)"]"#,
        r#""descision":"deny""#,
    ] {
        let printed = format!("{{\"decision\":\"allow\",{more}}}");
        assert!(read(Some(0), printed.as_bytes()).is_err(), "{more}");
    }
    assert!(read(Some(0), br#"{"decision":null}"#).is_err());
}

#[test]
fn no_hook_is_not_the_same_as_one_that_cannot_be_seen() {
    let root = folder("there", HOOKS);
    assert_eq!(there(&root), Ok(true));
    fs::remove_dir_all(root.join(".agents")).expect("removed");
    assert_eq!(there(&root), Ok(false));
    fs::write(root.join(".agents"), "").expect("a file");
    assert!(there(&root).is_err());
    fs::remove_file(root.join(".agents")).expect("removed");
    symlink("nowhere", root.join(".agents")).expect("a link");
    assert!(there(&root).is_err(), "a link that leads nowhere");
    let file = root.join("a-file");
    fs::write(&file, "").expect("a file");
    assert!(there(&file).is_err(), "a file is not a workspace");
}
