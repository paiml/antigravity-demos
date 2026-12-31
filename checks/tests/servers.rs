//! What the list of servers and the settings say about a tool.

use std::fs;
use std::path::Path;

const SERVERS: &str =
    r#"{ "mcpServers": { "workout": { "command": "workout", "args": ["mcp"] } } }"#;
const SETTINGS: &str = r#"{ "agentMode": "", "toolPermission": "request-review", "enableTerminalSandbox": false,
  "permissions": { "allow": ["mcp(workout/show)"], "ask": ["mcp(workout/purge)"], "deny": ["command(workout purge)"] } }"#;

fn check(servers: &str, settings: &str, tool: &str) -> Result<String, String> {
    let name = std::thread::current().name().expect("test").to_string();
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("servers")
        .join(name);
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("servers.json"), servers).expect("servers");
    fs::write(root.join("settings.json"), settings).expect("settings");
    checks::run(&root, &["tool", "settings.json", "servers.json", tool])
}

#[test]
fn deny_goes_before_ask_and_ask_before_allow() {
    let with = |from: &str, to: &str| SETTINGS.replace(from, to);
    let all = with("mcp(workout/show)", "mcp(*)");
    for (settings, tool, says) in [
        (
            SETTINGS,
            "workout/show",
            "allow, by mcp(workout/show)\nruns without a question",
        ),
        (
            SETTINGS,
            "workout/purge",
            "ask, by mcp(workout/purge)\na person is asked first",
        ),
        (
            SETTINGS,
            "workout/other",
            "none for this\na person is asked first",
        ),
        (
            &all,
            "workout/purge",
            "ask, by mcp(workout/purge)\na person is asked first",
        ),
        (
            &all,
            "workout/other",
            "allow, by mcp(*)\nruns without a question",
        ),
        (
            &with("command(workout purge)", "mcp(workout/*)"),
            "workout/show",
            "deny, by mcp(workout/*)\nnot run",
        ),
    ] {
        let said = check(SERVERS, settings, tool);
        assert_eq!(
            said,
            Ok(format!("servers: on\nrules: {says}")),
            "{settings}"
        );
    }
}

#[test]
fn a_tool_that_is_off_is_not_offered() {
    let with = |more: &str| SERVERS.replace("[\"mcp\"]", &format!("[\"mcp\"], {more}"));
    for (servers, why) in [
        (
            with(r#""disabledTools": ["purge"]"#),
            "purge is in disabledTools",
        ),
        (
            with(r#""enabledTools": ["show"]"#),
            "purge is not in enabledTools",
        ),
        (with(r#""disabled": true"#), "the server is disabled"),
        (
            SERVERS.replace("\"workout\":", "\"other\":"),
            "no server workout",
        ),
    ] {
        let said = check(&servers, SETTINGS, "workout/purge");
        assert_eq!(
            said,
            Ok(format!("servers: off, {why}\nnot offered to the agent"))
        );
    }
    let both = with(r#""enabledTools": ["show", "purge"]"#);
    assert!(check(&both, SETTINGS, "workout/purge").is_ok_and(|t| t.starts_with("servers: on")));
}

#[test]
fn what_is_not_read_here_is_red() {
    let fault = check(&SERVERS.replace("args", "arg"), SETTINGS, "workout/show");
    assert!(fault.is_err_and(|e| e.contains("unknown field `arg`")));
    let none = checks::run(
        Path::new("no-such-folder"),
        &["tool", "s.json", "m.json", "a/b"],
    );
    assert!(none.is_err_and(|e| e.starts_with("s.json: ")));
}

#[test]
fn a_target_is_a_server_and_a_tool() {
    for target in [
        "workout",
        "workout/",
        "/show",
        "workout/*",
        "*",
        "a/b/c",
        "workout/ show",
    ] {
        let fault = check(SERVERS, SETTINGS, target);
        assert_eq!(fault, Err(format!("not server/tool: {target}")));
    }
}
