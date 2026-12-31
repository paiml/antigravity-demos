//! The loop: send, read, run what is on the list, send the results. It always comes to an end.

use crate::answer::{Answer, Status};
use crate::tell;
use crate::tools;
use crate::transport::Transport;
use serde_json::{Value, json};
use std::fmt::Write;

/// Where the loop stops, whatever the agent still wants. The tokens are counted after each round,
/// so the last round can go over the limit.
pub struct Limits {
    pub rounds: u32,
    pub tokens: u64,
}

pub const LIMITS: Limits = Limits {
    rounds: 5,
    tokens: 200_000,
};

/// The work: the first request, what the person says after it, and the training log.
pub struct Work<'a> {
    pub first: &'a Value,
    pub then: Option<&'a str>,
    pub log: &'a str,
}

/// What we send next: the results of the open calls, or what the person says. Nothing means the end.
fn next(answer: &Answer, then: &mut Option<&str>, log: &str) -> Result<Option<Value>, String> {
    let calls = answer.open_calls();
    match (answer.status, calls.is_empty()) {
        (Status::RequiresAction, false) => Ok(Some(
            calls.iter().map(|call| tools::answer(call, log)).collect(),
        )),
        (Status::Completed, true) => Ok(then.take().map(Value::from)),
        (status, _) => Err(format!("{status:?} with {} open calls", calls.len())),
    }
}

/// The request after `answer`. It names the talk and the sandbox. The API wants the same tools again.
fn follow(first: &Value, answer: &Answer, input: Value) -> Value {
    let mut request = first.clone();
    request["input"] = input;
    request["previous_interaction_id"] = json!(answer.id);
    request["environment"] = json!(answer.environment_id);
    request
}

/// Work with the agent to the end. Gives what happened, round by round.
///
/// # Errors
/// What happened so far and the reason: a limit, no answer, a fault in it, a status that is not the
/// end, or another sandbox than in the first round.
pub fn run(work: &Work, limits: Limits, by: &mut dyn Transport) -> Result<String, String> {
    let (mut told, mut tokens, mut then) = (String::new(), 0, work.then);
    let (mut request, mut sandbox) = (work.first.clone(), None);
    for round in 1..=limits.rounds {
        let stop = |told: &str, reason: String| format!("{told}round {round}: {reason}");
        let answer = by.send(&request).and_then(|text| Answer::read(&text));
        let answer = answer.map_err(|e| stop(&told, e))?;
        let here = answer.environment_id.clone();
        if *sandbox.get_or_insert(here.clone()) != here {
            return Err(stop(&told, "another sandbox".to_string()));
        }
        let input = next(&answer, &mut then, work.log).map_err(|e| stop(&told, e))?;
        let used = answer.usage.total_tokens;
        let _ = writeln!(told, "round {round}: {:?}, {used} tokens", answer.status);
        told += &tell::round(&answer, input.as_ref());
        tokens += used;
        let Some(input) = input else {
            return Ok(told);
        };
        if tokens >= limits.tokens {
            return Err(stop(
                &told,
                format!("{tokens} tokens, the limit is reached"),
            ));
        }
        request = follow(work.first, &answer, input);
    }
    Err(format!(
        "{told}{} rounds, the limit is reached",
        limits.rounds
    ))
}
