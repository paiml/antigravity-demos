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
"#;

fn check(record: &str, settings: &str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("session")
        .join(std::thread::current().name().expect("test"));
    fs::create_dir_all(root.join(".agents")).expect("folder");
    for (file, text) in [
        ("r.toml", record),
        ("s.json", settings),
        (".agents/hooks.json", ""),
    ] {
        fs::write(root.join(file), text).expect(file);
    }
    checks::run(&root, &["session", "r.toml"])
}

#[test]
fn a_complete_record_passes() {
    assert_eq!(
        check(RECORD, SETTINGS),
        Ok("ok, sandbox on: true".to_string())
    );
}

#[test]
fn accept_edits_is_a_mode_too() {
    let settings = SETTINGS.replace("\"agentMode\": \"\"", "\"agentMode\": \"accept-edits\"");
    let record = RECORD.replace("\"default\"", "\"accept-edits\"");
    assert!(check(&record, &settings).is_ok());
}

#[test]
fn every_wrong_record_is_red() {
    for (from, to, says) in [
        ("\"1.6.6\"", "\"\"", "version or model"),
        ("2026-12-30", "yesterday", "date"),
        ("\"default\"", "\"auto\"", "mode"),
        ("\"agy --", "\"other --", "command"),
        ("--settings", "--set", "settings in the command"),
        ("trusted = true", "trusted = false", "trust"),
        ("\"works\"", "\"none\"", "hook"),
        ("listed = true", "listed = false", "hook in the list"),
        ("hook_listed = true\n", "", "hook_listed"),
        ("Mode   on", "Mode   off", "shown to be on: false"),
        (" --sandbox", "", "sandbox wanted: false"),
    ] {
        let wrong = RECORD.replacen(from, to, 1);
        assert!(wrong != RECORD, "{from}");
        let fault = check(&wrong, SETTINGS).expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    assert!(check(RECORD, "{}").is_err());
}
