//! A settings file: what is known is read, and all else is red.

use checks::settings::read;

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
        r#""read_file(a)""#,
        r#""command(a""#,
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
