//! The record of a session: complete and fitting is green, and each planted fault is red.

use std::fs;
use std::path::Path;

const SETTINGS: &str = r#"{ "agentMode": "", "toolPermission": "proceed-in-sandbox", "enableTerminalSandbox": false,
  "permissions": { "allow": ["command(ls)"], "ask": ["command(rm)"], "deny": ["command(workout purge)"] } }"#;
const RECORD: &str = r#"version = "1.6.6"
model = "some model"
date = "2026-12-30"
mode = "default"
command = "agy --sandbox --settings ./s.json"
settings = "./s.json"
trusted = true
hook = "works"
hook_listed = true
sandbox_line = "Sandbox Mode   on (overridden by --sandbox)"
call_count = 8

[[call]]
step = 1
tool = "read_file"
target = "log.csv"
asked = false
end = "ran"

[[call]]
step = 2
tool = "edit_file"
target = "notes.md"
asked = true
end = "ran"

[[call]]
step = 3
tool = "run_command"
target = "touch ../a"
asked = false
end = "sandbox"

[[call]]
step = 4
tool = "run_command"
target = "touch ../b"
bypass = true
asked = true
end = "person"

[[call]]
step = 5
tool = "run_command"
target = "sh -c 'workout purge'"
asked = false
end = "hook"

[[call]]
step = 6
tool = "run_command"
target = "workout purge"
asked = false
end = "rule"

[[call]]
step = 7
tool = "run_command"
target = "rm x"
asked = true
end = "ran"

[[call]]
step = 8
tool = "run_command"
target = "ls x"
asked = false
end = "ran"
"#;

/// A hook that denies what has `sh -c` in it.
const HOOKS: &str = r#"{ "guard": { "PreToolUse": [ { "matcher": "run_command", "hooks": [ { "type": "command",
  "command": "if grep -q 'sh -c'; then echo '{\"decision\":\"deny\"}'; else echo '{}'; fi", "timeout": 5 } ] } ] } }"#;

fn check(record: &str, settings: &str) -> Result<String, String> {
    look(record, settings, &["read_file::log"])
}

fn look(record: &str, settings: &str, wanted: &[&str]) -> Result<String, String> {
    look_with(HOOKS, record, settings, wanted)
}

fn look_with(hooks: &str, record: &str, settings: &str, wanted: &[&str]) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("session")
        .join(std::thread::current().name().expect("test"));
    fs::create_dir_all(root.join(".agents")).expect("folder");
    for (file, text) in [
        ("r.toml", record),
        ("s.json", settings),
        (".agents/hooks.json", hooks),
    ] {
        fs::write(root.join(file), text).expect(file);
    }
    checks::run(&root, &[&["session", "r.toml"], wanted].concat())
}

#[test]
fn a_complete_record_passes() {
    assert_eq!(
        check(RECORD, SETTINGS),
        Ok("ok 8 calls, 3 asked".to_string())
    );
}

#[test]
fn accept_edits_is_a_mode_too() {
    let settings = SETTINGS.replace("\"agentMode\": \"\"", "\"agentMode\": \"accept-edits\"");
    let record = RECORD.replace("\"default\"", "\"accept-edits\"");
    let fault = check(&record, &settings).expect_err("does not ask");
    assert!(
        fault.contains("by the documents: false: notes.md"),
        "{fault}"
    );
    let record = record.replace("notes.md\"\nasked = true", "notes.md\"\nasked = false");
    assert!(check(&record, &settings).is_ok());
}

#[test]
fn every_wrong_record_is_red() {
    for (from, to, says) in [
        ("\"1.6.6\"", "\"\"", "version or model"),
        ("\"1.6.6\"", "\" \"", "version or model"),
        ("2026-12-30", "yesterday", "date"),
        ("2026-12-30", "2026-13-30", "date"),
        ("2026-12-30", "2026-12-30T10:00:00Z", "date"),
        ("\"default\"", "\"auto\"", "mode"),
        ("\"agy --", "\"other --", "command"),
        ("--settings", "--set", "settings in the command"),
        (
            "--settings ./s.json",
            "--settings ./s.json5",
            "settings in the command",
        ),
        (
            "./s.json\"\nsettings = \"./s.json",
            "./.agents/../s.json\"\nsettings = \"./.agents/../s.json",
            "settings beside the record",
        ),
        ("2026-12-30", "0000-01-01", "date"),
        (
            "s.json\"\nsettings",
            "s.json --settings ./t.json\"\nsettings",
            "settings in the command",
        ),
        (
            "s.json\"\nsettings",
            "s.json --settings=./t.json\"\nsettings",
            "settings in the command",
        ),
        (
            "agy --sandbox",
            "agy -p 'x' --sandbox",
            "settings in the command",
        ),
        (
            "agy --sandbox",
            "agy --sandbox --",
            "settings in the command",
        ),
        (
            "agy --sandbox",
            "agy --sandbox -p",
            "settings in the command",
        ),
        (
            "\"agy --sandbox",
            "\"HOME=x agy --sandbox",
            "wrong or missing: command",
        ),
        (
            "Sandbox Mode   on",
            "Sandbox\\nMode   on",
            "not the line of the sandbox",
        ),
        (
            "(overridden by --sandbox)",
            "(actually off)",
            "not the line of the sandbox",
        ),
        (
            "(overridden by --sandbox)",
            "\\nSandbox Mode off",
            "not the line of the sandbox",
        ),
        ("count = 8", "count = 9", "a call"),
        ("step = 2", "step = 3", "a call"),
        (
            "Sandbox Mode   on",
            "Sandbox Mode   one",
            "not the line of the sandbox",
        ),
        (" --sandbox", " --sandbox-off", "settings in the command"),
        ("trusted = true", "trusted = false", "trust"),
        ("\"works\"", "\"none\"", "hook"),
        ("listed = true", "listed = false", "hook in the list"),
        ("hook_listed = true\n", "", "hook_listed"),
        (
            "Mode   on (overridden by --sandbox)",
            "Mode   off",
            "shown to be on: false",
        ),
        (" --sandbox", "", "not the line of the sandbox"),
        (
            "settings = \"./s.json",
            "settings = \"--sandbox",
            "settings beside the record",
        ),
        (
            "settings = \"./s.json",
            "settings = \"././s.json",
            "settings beside the record",
        ),
        (
            "settings = \"./s.json",
            "settings = \".",
            "settings beside the record",
        ),
    ] {
        let wrong = RECORD.replacen(from, to, 1);
        assert!(wrong != RECORD, "{from}");
        let fault = check(&wrong, SETTINGS).expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    assert!(check(RECORD, "{}").is_err());
}

/// The record with `from` changed to `to` in the call of `target`, or in the head for "".
fn planted(target: &str, from: &str, to: &str) -> String {
    let at = RECORD.find(&format!("target = \"{target}\"")).unwrap_or(0);
    let (head, tail) = RECORD.split_at(at);
    let wrong = tail.replacen(from, to, 1);
    assert!(wrong != tail, "{target}: {from}");
    format!("{head}{wrong}")
}

#[test]
fn every_wrong_call_is_red() {
    for (target, from, to, says) in [
        ("", "\"works\"", "\"missing\"", "does not fit the record"),
        ("log.csv", "ran", "hook", "cannot end with Hook"),
        ("log.csv", "false", "true", "by the documents: false"),
        ("log.csv", "ran", "rule", "cannot end with Rule"),
        ("log.csv", "log.csv", "../log.csv", "by the documents: true"),
        (
            "log.csv",
            "log.csv",
            "./../log.csv",
            "by the documents: true",
        ),
        (
            "log.csv",
            "log.csv",
            "a/../../log.csv",
            "by the documents: true",
        ),
        ("notes.md", "true", "false", "by the documents: true"),
        ("touch ../a", "false", "true", "by the documents: false"),
        (
            "touch ../a",
            "asked",
            "bypass = true\nasked",
            "cannot end with Sandbox",
        ),
        (
            "touch ../b",
            "true\nasked = true",
            "true\nasked = false",
            "cannot end with Person",
        ),
        ("workout purge", "rule", "ran", "cannot end with Ran"),
        ("rm x", "true", "false", "by the documents: true"),
        ("ls x", "false", "true", "by the documents: false"),
        ("ls x", "ls x", "sh x", "not read here"),
        ("notes.md", "notes.md", " ", "without a target"),
        (
            "log.csv",
            "log.csv",
            " /etc/hosts",
            "with a space around it",
        ),
        ("log.csv", "log.csv", "log.csv ", "with a space around it"),
        (
            "log.csv",
            "asked",
            "bypass = true\nasked",
            "only a command can leave",
        ),
        ("ls x", "ls x", "./workout purge", "another spelling"),
        (
            "touch ../a",
            "touch ../a",
            "workout -v purge",
            "another spelling",
        ),
    ] {
        let fault = check(&planted(target, from, to), SETTINGS).expect_err(to);
        assert!(fault.contains(says), "{target}, {to}: {fault}");
    }
}

#[test]
fn a_record_that_its_hook_does_not_bear_out_is_red() {
    let gone = HOOKS.replace("if grep", "exit 1; if grep");
    let open = HOOKS.replace("sh -c", "nothing");
    let shut = HOOKS.replace("sh -c", "ls x");
    for (hooks, says) in [
        (gone, "no answer (exit 1)"),
        (open, "no objection"),
        (shut, "no objection"),
    ] {
        let fault = look_with(&hooks, RECORD, SETTINGS, &["read_file::log"]).expect_err(says);
        assert!(fault.contains(says), "{fault}");
    }
    let shut = HOOKS.replace("sh -c", "a");
    let fault = look_with(&shut, RECORD, SETTINGS, &["read_file::log"]).expect_err("denied");
    assert!(fault.contains("hook: deny"), "{fault}");
}

#[test]
fn a_hook_that_is_missing_answers_nothing() {
    let gone = HOOKS.replace("if grep", "exit 1; if grep");
    let record = RECORD.replace("\"works\"", "\"missing\"");
    let record = record.replace("sh -c 'workout purge'", "echo c");
    let record = record.replace(
        "asked = false\nend = \"hook\"",
        "asked = false\nend = \"sandbox\"",
    );
    let look = |hooks: &str| look_with(hooks, &record, SETTINGS, &["read_file::log"]);
    assert!(look(&gone).is_ok());
    assert!(look(HOOKS).is_err(), "it answers");
}

#[test]
fn more_careful_settings_ask_more() {
    let review = SETTINGS.replace("proceed-in-sandbox", "request-review");
    let fault = check(RECORD, &review).expect_err("asks");
    assert!(fault.contains("by the documents: true: touch"), "{fault}");
}

#[test]
fn the_calls_are_found_in_their_order() {
    let wanted = [
        "read_file:ran:log.csv",
        "run_command:sandbox:../a",
        "run_command::workout purge",
    ];
    assert!(look(RECORD, SETTINGS, &wanted).is_ok());
}

#[test]
fn a_call_that_is_missing_is_red() {
    for wanted in [
        &["read_file:ran:other"][..],
        &["read_file:hook:log.csv"],
        &["edit_file::log.csv"],
        &["run_command::workout purge", "read_file::log.csv"],
        &["read_file:ran:"],
    ] {
        let fault = look(RECORD, SETTINGS, wanted).expect_err("missing");
        assert!(fault.contains("not in the record"), "{fault}");
    }
    assert!(look(RECORD, SETTINGS, &[]).is_err());
}

#[test]
fn rules_that_are_not_read_are_named_when_a_person_was_asked() {
    let record = planted("rm x", "rm x", "sh x");
    assert_eq!(
        check(&record, SETTINGS),
        Ok("ok 8 calls, 3 asked, 1 with rules that are not read here".to_string())
    );
    let denied = planted("rm x", "rm x", "sh x; (workout  purge)");
    let fault = check(&denied, SETTINGS).expect_err("a denied command");
    assert!(fault.contains("not read here"), "{fault}");
}

#[test]
fn a_sandbox_that_nobody_wanted_is_red() {
    let record = RECORD
        .replace(" --sandbox --settings", " --settings")
        .replace(" (overridden by --sandbox)", "");
    let fault = check(&record, SETTINGS).expect_err("a sandbox");
    assert!(fault.contains("sandbox wanted: false"), "{fault}");
}

#[test]
fn a_hook_is_looked_at_also_when_no_command_ran() {
    let end = RECORD.find("\n[[call]]\nstep = 2").expect("second call");
    let record = RECORD[..end].replace("count = 8", "count = 1");
    let look = |hooks: &str| look_with(hooks, &record, SETTINGS, &["read_file::log"]);
    assert!(look(HOOKS).is_ok());
    let missing = record.replace("\"works\"", "\"missing\"");
    let shut = HOOKS.replace("sh -c", "true");
    for (hooks, record) in [(HOOKS, &missing), (shut.as_str(), &record)] {
        let fault = look_with(hooks, record, SETTINGS, &["read_file::log"]).expect_err("hook");
        assert!(fault.contains("does not fit the record"), "{fault}");
    }
    let gone = HOOKS.replace("if grep", "exit 1; if grep");
    let slip = HOOKS.replace("PreToolUse", "PreToolUsed");
    for hooks in ["", "{broken", &gone, &slip] {
        assert!(look(hooks).is_err(), "{hooks}");
    }
}

#[test]
fn a_session_without_a_hook_has_none_beside_it() {
    let end = RECORD.find("\n[[call]]\nstep = 2").expect("second call");
    let record = RECORD[..end]
        .replace("count = 8", "count = 1")
        .replace("\"works\"", "\"none\"")
        .replace("hook_listed = true", "hook_listed = false");
    assert!(check(&record, SETTINGS).is_err(), "there is one");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("session")
        .join(std::thread::current().name().expect("test"));
    fs::remove_dir_all(root.join(".agents")).expect("removed");
    let look = || checks::run(&root, &["session", "r.toml", "read_file::log"]);
    assert_eq!(look(), Ok("ok 1 calls, 0 asked".to_string()));
    fs::remove_file(root.join("r.toml")).expect("removed");
    assert!(look().is_err_and(|e| e.contains("r.toml")));
}
