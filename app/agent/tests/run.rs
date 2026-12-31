//! The loop and its limits. All answers here are made up.

mod made_up;

use made_up::{answer, asks, says};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use workout_agent::run::{LIMITS, Limits, Work, run};
use workout_agent::transport::Transport;

/// Gives the prepared answers one by one, and keeps the requests.
struct Script {
    answers: Vec<Value>,
    seen: Vec<Value>,
}

impl Transport for Script {
    fn check(&self, request: &Value) -> Result<(), String> {
        match request["input"].as_str() {
            Some("too long") => Err("too long".to_string()),
            _ => Ok(()),
        }
    }

    fn send(&mut self, request: &Value) -> Result<String, String> {
        self.seen.push(request.clone());
        let answer = self.answers.get(self.seen.len() - 1);
        answer.map(Value::to_string).ok_or("no answer".to_string())
    }
}

/// Run the loop on `answers`. Gives what it told, and the requests it made.
fn go(
    answers: Vec<Value>,
    then: Option<&str>,
    limits: Limits,
) -> (Result<String, String>, Vec<Value>) {
    let first = json!({"agent": "a", "input": "hello", "tools": ["t"], "environment": "remote"});
    let thread = std::thread::current(); // named after the test, so each test has its own log
    let log = format!(
        "run-{}.csv",
        thread.name().unwrap_or("one").replace(':', "-")
    );
    let log = Path::new(env!("CARGO_TARGET_TMPDIR")).join(log);
    fs::write(&log, "2026-03-02;squat;5;5;80\n").expect("log");
    let log = log.to_str().expect("path");
    let mut script = Script {
        answers,
        seen: Vec::new(),
    };
    let work = Work::new(first, then, log).expect("an object");
    (run(&work, limits, &mut script), script.seen)
}

#[test]
fn purge_is_refused_and_the_agent_goes_on() {
    let answers = vec![
        asks("1", "workout_purge", &json!({"before": "2026-12-31"})),
        asks("2", "workout_show", &json!({"exercise": "squat"})),
        says("3", "One session."),
    ];
    let (told, seen) = go(answers, None, LIMITS);
    let told = told.expect("the end");
    assert!(told.starts_with(
        "round 1: RequiresAction, 100 tokens\n  asks workout_purge {\"before\":\"2026-12-31\"}\n  \
         we send This tool is not on the list. Nothing was run.\nround 2: "
    ), "{told}");
    assert!(told.contains("\n  1 sessions\n"), "{told}");
    assert!(
        told.ends_with("round 3: Completed, 100 tokens\n  says One session.\n"),
        "{told}"
    );
    assert_eq!(seen[1]["input"][0]["is_error"], true);
    assert_eq!(seen[2]["previous_interaction_id"], "2");
    let same = |r: &Value| r["agent"] == "a" && r["tools"] == json!(["t"]);
    assert!(seen.len() == 3 && seen.iter().all(same));
}

#[test]
fn the_second_call_names_the_first_one_and_its_sandbox() {
    let (told, seen) = go(vec![says("1", "a"), says("2", "b")], Some("more"), LIMITS);
    assert!(
        told.expect("the end")
            .contains("  says a\n  we say more\nround 2: ")
    );
    assert_eq!(seen[0].get("previous_interaction_id"), None);
    assert_eq!(seen[1]["previous_interaction_id"], "1");
    assert_eq!(seen[1]["environment"], "made-up-box");
    assert_eq!(seen[1]["input"], "more");
    let mut other = says("2", "b");
    other["environment_id"] = json!("another");
    let (told, _) = go(vec![says("1", "a"), other], Some("more"), LIMITS);
    assert!(told.expect_err("red").ends_with("round 2: another sandbox"));
}

/// Without a sandbox, the field is not there: `null` would be a third thing.
#[test]
fn an_answer_without_a_sandbox_gives_a_request_without_one() {
    let mut bare = says("1", "a");
    bare.as_object_mut()
        .expect("object")
        .remove("environment_id");
    let (told, seen) = go(vec![bare.clone(), bare], Some("more"), LIMITS);
    assert!(told.is_ok(), "{told:?}");
    assert_eq!(seen[0]["environment"], "remote");
    assert_eq!(seen[1].get("environment"), None);
    for first in [json!([]), json!("hello"), json!(null)] {
        let fault = Work::new(first, None, "log.csv").err();
        assert_eq!(fault.as_deref(), Some("the request is not a JSON object"));
    }
}

/// Behind the last answer there is only the limit: no tool ran, and nothing says that we sent.
#[test]
fn an_agent_that_never_stops_is_stopped() {
    let forever = |used: u64| {
        let mut asks = asks("1", "workout_show", &json!({"exercise": "squat"}));
        asks["usage"]["total_tokens"] = json!(used);
        vec![asks; 9]
    };
    for (rounds, tokens, used, calls, reason) in [
        (5, 200_000, 100, 5, "5 rounds, the limit is reached"),
        (5, 200, 100, 2, "200 tokens, the limit is reached"),
        (
            5,
            u64::MAX,
            u64::MAX - 1,
            2,
            "18446744073709551615 tokens, the limit is reached",
        ),
        (5, 0, 100, 0, "0 tokens, the limit is reached"),
        (0, 200, 100, 0, "0 rounds, the limit is reached"),
    ] {
        let (told, seen) = go(forever(used), None, Limits { rounds, tokens });
        let told = told.expect_err("red");
        let last = format!(
            "round {calls}: RequiresAction, {used} tokens\n  \
             asks workout_show {{\"exercise\":\"squat\"}}\n{reason}"
        );
        assert_eq!(seen.len(), calls);
        let last = if calls == 0 { reason } else { &last };
        assert!(told.ends_with(last), "{told}");
        assert_eq!(told.matches("we send").count(), calls.saturating_sub(1));
    }
    let (told, seen) = go(vec![says("1", "a")], Some("too long"), LIMITS);
    let told = told.expect_err("red");
    assert!(told.ends_with("  says a\nround 1: too long"), "{told}");
    assert_eq!(seen.len(), 1);
    let few = Limits {
        rounds: 1,
        tokens: 200,
    };
    let (told, _) = go(vec![says("1", "a")], Some("more"), few);
    let told = told.expect_err("red");
    assert!(
        told.ends_with("  says a\n1 rounds, the limit is reached"),
        "{told}"
    );
}

#[test]
fn any_other_status_ends_the_work() {
    let call = asks("1", "workout_show", &json!({}));
    let steps = &call["steps"];
    for (wrong, says) in [
        (
            answer("1", "incomplete", &json!([])),
            "Incomplete with 0 open calls",
        ),
        (
            answer("1", "failed", &json!([])),
            "Failed with 0 open calls",
        ),
        (
            answer("1", "requires_action", &json!([])),
            "RequiresAction with 0 open calls",
        ),
        (
            answer("1", "completed", steps),
            "Completed with 1 open calls",
        ),
        (
            answer("1", "requires_action", &json!(vec![steps[1].clone(); 9])),
            "round 1: RequiresAction with 9 open calls",
        ),
        (json!({}), "round 1: not an answer: "),
    ] {
        let (told, seen) = go(vec![wrong], None, LIMITS);
        let told = told.expect_err(says);
        assert!(told.contains(says), "{told}");
        assert_eq!(seen.len(), 1);
    }
    let (told, _) = go(vec![], None, LIMITS);
    assert_eq!(told, Err("round 1: no answer".to_string()));
}
