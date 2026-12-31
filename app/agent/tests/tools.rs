//! What runs and what does not. All calls here are made up.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use workout_agent::answer::Call;
use workout_agent::tools::answer;

const LOG: &str = "2026-03-02;squat;5;5;80\n2026-03-09;squat;5;5;82.5\n";

/// Ask for `name` on a log of its own. Gives the answer, and the log after it.
fn ask(test: &str, name: &str, arguments: &Value) -> (Value, String) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{test}.csv"));
    fs::write(&path, LOG).expect("log");
    let call = Call {
        id: "made-up".to_string(),
        name: name.to_string(),
        arguments: arguments.as_object().expect("object").clone(),
    };
    let answer = answer(&call, path.to_str().expect("path"));
    (answer, fs::read_to_string(&path).expect("log"))
}

#[test]
fn show_runs_and_its_output_goes_back() {
    let (answer, _) = ask("show", "workout_show", &json!({"exercise": "squat"}));
    assert_eq!(answer["type"], "function_result");
    assert_eq!(answer["call_id"], "made-up");
    assert_eq!(answer["name"], "workout_show");
    assert_eq!(answer.get("is_error"), None);
    let text = answer["result"]["output"].as_str().expect("output");
    assert!(text.ends_with("82.5 kg\n2 sessions\n"), "{text}");
}

#[test]
fn purge_is_refused_and_the_log_stays() {
    for name in [
        "workout_purge",
        "workout purge",
        "purge",
        "Workout_show",
        "",
    ] {
        let (answer, log) = ask("purge", name, &json!({"before": "2026-12-31"}));
        assert_eq!(answer["is_error"], true, "{name}");
        assert_eq!(answer["call_id"], "made-up");
        let text = "This tool is not on the list. Nothing was run.";
        assert_eq!(answer["result"], json!({ "error": text }));
        assert_eq!(log, LOG, "{name}");
    }
}

/// Whatever stands in the argument, it is one word behind `show`.
#[test]
fn no_argument_makes_show_another_command() {
    for arguments in [
        json!({"exercise": "squat; workout purge --before 2026-12-31"}),
        json!({"exercise": "$(workout purge --before 2026-12-31)"}),
        json!({"exercise": "--before"}),
        json!({"exercise": "--json"}),
        json!({"exercise": ["squat", "purge"]}),
        json!({"exercise": "squat", "command": "purge"}),
        json!({}),
    ] {
        let (answer, log) = ask("words", "workout_show", &arguments);
        assert_eq!(answer["is_error"], true, "{arguments}");
        assert!(answer["result"]["error"].is_string(), "{arguments}");
        assert_eq!(log, LOG, "{arguments}");
    }
}
