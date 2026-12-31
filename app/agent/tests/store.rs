//! A session in files: written and run again. All answers here are made up.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use workout_agent::store::{Record, Replay};
use workout_agent::transport::Transport;

/// Always the same made-up answer.
struct Same(Value);

impl Transport for Same {
    fn send(&mut self, _: &Value) -> Result<String, String> {
        Ok(self.0.to_string())
    }
}

/// An empty place for one test.
fn place(name: &str) -> PathBuf {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("store-{name}"));
    let _ = fs::remove_dir_all(&place);
    fs::create_dir_all(&place).expect("folder");
    place
}

/// Two recorded calls in the folder `raw` of a new place.
fn session(name: &str) -> PathBuf {
    let place = place(name);
    let mut same = Same(
        json!({"id": "real-1", "environment_id": "real-2", "account": "real-3",
        "steps": [{"type": "thought", "signature": "real-4"},
            {"type": "function_call", "id": "real-5", "name": "f", "arguments": {"id": "stays"}}]}),
    );
    let mut record = Record::new(&mut same, &place.join("raw")).expect("new");
    record
        .send(&json!({"input": "a", "environment": "remote"}))
        .expect("answer");
    let second = json!({"previous_interaction_id": "real-1", "environment": "real-2",
        "input": [{"type": "function_result", "call_id": "real-5"}]});
    record.send(&second).expect("answer");
    place
}

#[test]
fn a_replay_wants_the_same_requests() {
    let raw = session("replay").join("raw");
    let mut replay = Replay::new(&raw);
    let first = json!({"input": "a", "environment": "remote"});
    assert!(replay.send(&first).expect("answer").contains("real-1"));
    assert!(
        replay
            .end()
            .expect_err("one more")
            .ends_with("nobody asked for this call")
    );
    let fault = replay.send(&first).expect_err("another request");
    assert!(
        fault.contains("2-request.json: not what we send now"),
        "{fault}"
    );
    assert_eq!(replay.end(), Ok(()));
    assert!(
        replay
            .send(&first)
            .expect_err("no file")
            .contains("3-request.json: ")
    );
    fs::remove_file(raw.join("1-answer.json")).expect("removed");
    let fault = Replay::new(&raw).send(&first).expect_err("no answer");
    assert!(fault.contains("1-answer.json: "), "{fault}");
}

#[test]
fn no_session_is_written_over_another_one() {
    let place = session("over");
    let mut same = Same(json!({}));
    assert!(Record::new(&mut same, &place.join("raw")).is_err());
    let gone = place.join("gone");
    let mut record = Record::new(&mut same, &gone).expect("new");
    fs::remove_dir(&gone).expect("removed");
    assert!(record.send(&json!({})).is_err());
}
