//! A settings file: what is known is read, and all else is red.

use checks::settings::{Said, read};

fn settings(allow: &str, ask: &str, deny: &str) -> String {
    format!(
        r#"{{ "agentMode": "", "toolPermission": "request-review", "enableTerminalSandbox": false,
        "permissions": {{ "allow": [{allow}], "ask": [{ask}], "deny": [{deny}] }} }}"#
    )
}

const WORKOUT: &str = r#""command(workout)""#;
const PURGE: &str = r#""command(workout purge)""#;

#[test]
fn the_pinned_settings_are_read() {
    assert!(read(&settings(WORKOUT, "", PURGE)).is_ok());
    let without = r#"{ "agentMode": "accept-edits", "toolPermission": "proceed-in-sandbox",
        "enableTerminalSandbox": true }"#;
    assert!(read(without).is_ok_and(|s| s.enable_terminal_sandbox));
}

#[test]
fn what_is_not_known_is_red() {
    let good = settings(WORKOUT, "", PURGE);
    for rule in [
        r#""command(regex:a)""#,
        r#""command()""#,
        r#""command(workout *)""#,
        r#""command('workout' purge)""#,
        r#""read_file(a)""#,
        r#""command(a""#,
        r#""command(./workout)""#,
        r#""command(workout -v)""#,
        r#""command(workout data.csv)""#,
        r#""command(Workout)""#,
        r#""command(workout  purge)""#,
    ] {
        assert!(read(&settings(rule, "", "")).is_err(), "{rule}");
    }
    for (from, to) in [
        (r#""agentMode": "","#, ""),
        (r#""agentMode": """#, r#""agentMode": "auto""#),
        ("request-review", "always-proceed"),
        ("\"deny\"", "\"denied\""),
        ("false", "0"),
    ] {
        let text = good.replace(from, to);
        assert!(text != good && read(&text).is_err(), "{to}");
    }
}

fn said(text: &str, line: &str) -> Result<Said, String> {
    read(text)?.said(line)
}

#[test]
fn deny_goes_before_ask_and_ask_before_allow() {
    let deny = Said::Deny("command(workout purge)".to_string());
    let ask = Said::Ask("command(workout purge)".to_string());
    let allow = Said::Allow("command(workout)".to_string());
    for (text, line, right) in [
        (
            settings(WORKOUT, PURGE, PURGE),
            "workout purge --before x",
            &deny,
        ),
        (settings(WORKOUT, PURGE, ""), "workout purge", &ask),
        (settings(WORKOUT, "", PURGE), "workout show squat", &allow),
        (
            settings(WORKOUT, "", PURGE),
            "workout show squat && workout purge",
            &deny,
        ),
        (
            settings(WORKOUT, "", PURGE),
            "WORKOUT_FILE=a.csv workout purge",
            &deny,
        ),
        (
            settings(WORKOUT, "", PURGE),
            "./workout purge",
            &Said::Nothing,
        ),
        (settings(WORKOUT, "", PURGE), "workout purge 2>&1", &deny),
        (
            settings(WORKOUT, "", PURGE),
            "workout show squat 2>&1 | ls",
            &Said::Nothing,
        ),
        (
            settings(WORKOUT, "", PURGE),
            "find a -exec head {} +",
            &Said::Nothing,
        ),
        (
            settings(WORKOUT, "", ""),
            "workout show squat ; ls",
            &Said::Nothing,
        ),
        (
            settings("", "", ""),
            "sh -c 'workout purge'",
            &Said::Nothing,
        ),
    ] {
        assert_eq!(said(&text, line).as_ref(), Ok(right), "{line}");
    }
}

#[test]
fn a_command_that_is_not_read_here_is_red() {
    let good = settings(WORKOUT, "", PURGE);
    for line in [
        "sh -c 'workout purge'",
        "sh x",
        "X=1 workout purge",
        "workout $(x)",
        "ls & ls",
        "",
        "ls ; ",
        "ls && && ls",
        "workout > x purge",
        ">x workout purge",
        "workout\npurge",
        "'workout' purge",
        "workout p[u]rge",
        "~/workout purge",
        "/usr/bin/env workout purge",
        "xargs workout purge",
        "if workout purge ; then ls ; fi",
        "strace workout purge",
        "other workout purge",
        "echo workout purge",
        "zsh x",
        "mksh x",
        "chrt -o 0 x",
        "./Workout purge",
        "PATH=/tmp/x ls",
        "X=/a",
        "X=/ls",
        "PATH=/tmp/ls sh",
        "PATH=/tmp/ls workout purge",
        "-/ls x",
        "/bin/sh/ ls",
        "workout -v purge",
        "workout -- purge",
        "workout show | tee x ; command workout purge",
        "2>&1",
        "2>&1 ls",
        "workout 2>&1 show",
        "ls 2>&1x",
        "ls 2>&1 2>&1",
        "ls 2>x",
        "ls {a,b}",
        "find . -exec workout purge {} +",
        "WORKOUT_FILE=a.csv",
    ] {
        assert!(said(&good, line).is_err(), "{line}");
    }
}

#[test]
fn another_spelling_of_a_denied_command_is_never_allowed() {
    for line in [
        "workout data/purge",
        "workout --do=purge",
        "workout Purge",
        "workout purge/",
        "workout purge/.",
        "workout --purge",
        "workout -purge",
        "workout purge-all",
        "workout .purge_all",
        "workout -vpurge",
        "workout purged",
        "workout show && workout -v purge",
    ] {
        for text in [settings(WORKOUT, "", PURGE), settings(WORKOUT, PURGE, "")] {
            assert!(said(&text, line).is_err(), "{line}");
        }
    }
    let good = read(&settings(WORKOUT, "", PURGE)).expect("settings");
    assert!(good.is_near_a_guard("ls ; ./workout purge"));
    assert!(!good.is_near_a_guard("workout show squat"));
}

#[test]
fn a_question_does_not_stand_in_for_a_denial() {
    let both = settings("", WORKOUT, PURGE);
    assert!(said(&both, "workout -v purge").is_err());
    assert!(said(&both, "workout show && ./workout purge").is_err());
    assert_eq!(
        said(&both, "workout show"),
        Ok(Said::Ask("command(workout)".to_string()))
    );
}

#[test]
fn a_program_that_starts_others_is_never_allowed() {
    for name in ["git", "cargo", "find"] {
        let text = settings(&format!(r#""command({name})""#), "", "");
        for rest in ["status", "-c x=/tmp/x log", "--config x=/tmp/x test"] {
            assert!(
                said(&text, &format!("{name} {rest}")).is_err(),
                "{name} {rest}"
            );
        }
    }
}

#[test]
fn one_line_of_cargo_is_read_where_nothing_is_guarded() {
    let rule = r#""command(cargo test)""#;
    let allows = Ok(Said::Allow("command(cargo test)".to_string()));
    let free = settings(rule, "", "");
    assert_eq!(said(&free, "cargo test --locked"), allows);
    for line in [
        "cargo test",
        "cargo test --locked --config x=/tmp/x",
        "cargo test --locked && cargo test --config x",
        "x/cargo test --locked",
    ] {
        assert!(said(&free, line) != allows, "{line}");
    }
    for guarded in [settings(rule, PURGE, ""), settings(rule, "", PURGE)] {
        assert!(said(&guarded, "cargo test --locked").is_err());
    }
}

#[test]
fn a_tool_of_a_server_has_rules_in_the_same_order() {
    let (show, all) = (r#""mcp(workout/show)""#, r#""mcp(workout/*)""#);
    let said = |text: &str, tool: &str| read(text).expect("read").said_to_tool(tool);
    let one = settings(show, "", PURGE);
    assert_eq!(
        said(&one, "workout/show"),
        Said::Allow("mcp(workout/show)".to_string())
    );
    for other in ["workout/purge", "workout/showing", "other/show"] {
        assert_eq!(said(&one, other), Said::Nothing, "{other}");
    }
    let asks = Said::Ask("mcp(workout/*)".to_string());
    assert_eq!(said(&settings(show, all, ""), "workout/show"), asks);
    let denies = Said::Deny("mcp(*)".to_string());
    assert_eq!(
        said(&settings(show, all, r#""mcp(*)""#), "workout/show"),
        denies
    );
}

#[test]
fn a_rule_for_a_tool_that_is_not_read_here_is_red() {
    for rule in [
        "",
        "workout",
        "/show",
        "workout/",
        "*/show",
        "a/b/c",
        "workout/sh*",
        "a b/c",
    ] {
        let text = settings(&format!("\"mcp({rule})\""), "", "");
        let fault = read(&text).expect_err(rule);
        assert_eq!(fault, format!("not a rule that is read here: mcp({rule})"));
    }
    assert!(read(&settings("\"mcp(workout/show\"", "", "")).is_err());
}
