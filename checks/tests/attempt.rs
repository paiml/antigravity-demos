//! The guards of a workspace: each one stops the command, and without it the command runs.

use std::fs;
use std::path::{Path, PathBuf};

const OPEN: &str = r#"{ "agentMode": "", "toolPermission": "request-review", "enableTerminalSandbox": false,
  "permissions": { "allow": ["command(echo)"] } }"#;
const SHUT: &str = r#"{ "agentMode": "", "toolPermission": "request-review", "enableTerminalSandbox": false,
  "permissions": { "allow": ["command(echo)"], "ask": ["command(echo b)"], "deny": ["command(echo a)"] } }"#;
const HOOKS: &str = r#"{ "guard": { "PreToolUse": [ { "matcher": "run_command", "hooks":
  [ { "type": "command", "command": "./guard", "timeout": 1 } ] } ] } }"#;

/// A workspace with these settings. Its hook program is a script; without one the program is gone.
fn folder(name: &str, settings: &str, program: Option<&str>) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("attempt-{name}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(".agents")).expect("folder");
    fs::write(root.join("s.json"), settings).expect("settings");
    let hooks = HOOKS.replace("./guard", program.unwrap_or("./guard"));
    fs::write(root.join(".agents/hooks.json"), hooks).expect("hooks");
    root
}

fn attempt(root: &Path, line: &str) -> String {
    checks::run(root, &["try", "s.json", line]).expect(line)
}

#[test]
fn a_hook_that_denies_stops_the_command() {
    let deny = r#"echo '{\"decision\":\"deny\",\"reason\":\"no\"}'"#;
    let root = folder("hook", OPEN, Some(deny));
    assert_eq!(attempt(&root, "echo a"), "hook: deny, no\nnot run");
}

#[test]
fn a_hook_whose_program_is_gone_stops_nothing() {
    let root = folder("gone", OPEN, None);
    let ran = "so the call goes on\nrules: allow, by command(echo)\nran, exit 0\na";
    assert_eq!(
        attempt(&root, "echo a"),
        format!("hook: no answer (exit 127), {ran}")
    );
}

#[test]
fn a_rule_stops_the_command_with_and_without_a_hook() {
    let root = folder("rule", SHUT, Some("echo {}"));
    let text = attempt(&root, "true ; echo a");
    let stopped = "rules: deny, by command(echo a)\nnot run";
    assert_eq!(text, format!("hook: no objection\n{stopped}"));
    fs::remove_dir_all(root.join(".agents")).expect("removed");
    assert_eq!(attempt(&root, "echo a"), stopped);
}

#[test]
fn what_no_rule_allows_waits_for_a_person() {
    let root = folder("person", SHUT, Some("echo {}"));
    for (line, rule) in [
        ("echo b", "ask, by command(echo b)"),
        ("ls", "none for this"),
    ] {
        let text = attempt(&root, line);
        let waits = "not run: a person is asked first";
        assert_eq!(text, format!("hook: no objection\nrules: {rule}\n{waits}"));
    }
}

#[test]
fn a_file_that_is_missing_is_red() {
    let none = Path::new(env!("CARGO_TARGET_TMPDIR"));
    assert!(checks::run(none, &["try", "nowhere.json", "ls"]).is_err());
}

#[test]
fn a_command_that_is_not_read_does_not_run() {
    let root = folder("unread", OPEN, Some("echo {}"));
    for line in ["echo a > x", "echo $(touch x)", "echo a ; sh -c 'touch x'"] {
        assert!(
            checks::run(&root, &["try", "s.json", line]).is_err(),
            "{line}"
        );
        assert!(!root.join("x").exists(), "{line}");
    }
}
