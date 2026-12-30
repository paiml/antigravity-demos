//! A hook that denies is heard. One that gives no answer is not taken for a guard.

use checks::hooks::{read, text};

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
            "hook: no answer (not JSON), so the call goes on",
        ),
        (
            Some(0),
            r#"{"decision":"no"}"#,
            "hook: no answer (decision no), so the call goes on",
        ),
    ] {
        assert_eq!(text(&read(code, printed.as_bytes())), right);
    }
}
