//! The loop: send, read, run what is on the list, send the results. It always comes to an end.

use crate::answer::{Answer, Status};
use crate::tell;
use crate::tools::{self, MOST_CALLS};
use crate::transport::Transport;
use serde_json::{Map, Value, json};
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

impl Limits {
    /// May we send once more, after so many rounds and tokens?
    fn allow(&self, rounds: u32, tokens: u64) -> Result<(), String> {
        if tokens >= self.tokens {
            return Err(format!("{tokens} tokens, the limit is reached"));
        }
        if rounds >= self.rounds {
            return Err(format!("{rounds} rounds, the limit is reached"));
        }
        Ok(())
    }
}

/// The work: the first request, what the person says after it, and the training log.
pub struct Work<'a> {
    first: Map<String, Value>,
    then: Option<&'a str>,
    log: &'a str,
}

impl<'a> Work<'a> {
    /// # Errors
    /// A request that is no JSON object. The API would refuse it, and we could not go on from it.
    pub fn new(first: Value, then: Option<&'a str>, log: &'a str) -> Result<Self, String> {
        match first {
            Value::Object(first) => Ok(Self { first, then, log }),
            _ => Err("the request is not a JSON object".to_string()),
        }
    }

    /// The first request.
    #[must_use]
    pub fn request(&self) -> Value {
        Value::Object(self.first.clone())
    }

    /// The request after `answer`. It names the talk and the sandbox, if there is one. The API wants
    /// the same tools again.
    fn follow(&self, answer: &Answer, input: &Value) -> Value {
        let mut request = self.first.clone();
        request.remove("environment");
        let sandbox = answer.environment_id.iter();
        request.extend(sandbox.map(|id| ("environment".to_string(), json!(id))));
        request.insert("input".to_string(), input.clone());
        request.insert("previous_interaction_id".to_string(), json!(answer.id));
        Value::Object(request)
    }
}

/// Is there something to send after this answer: results of calls, or what the person says?
/// More calls than `MOST_CALLS` are a fault too.
fn goes_on(answer: &Answer, then: Option<&str>) -> Result<bool, String> {
    let calls = answer.open_calls().len();
    match (answer.status, calls) {
        (Status::RequiresAction, 1..=MOST_CALLS) => Ok(true),
        (Status::Completed, 0) => Ok(then.is_some()),
        (status, _) => Err(format!("{status:?} with {calls} open calls")),
    }
}

/// What we send next. Here the tools run.
fn input(answer: &Answer, then: &mut Option<&str>, log: &str) -> Value {
    let calls = answer.open_calls();
    if calls.is_empty() {
        return json!(then.take());
    }
    calls.iter().map(|call| tools::answer(call, log)).collect()
}

/// Work with the agent to the end. Gives what happened, round by round.
///
/// # Errors
/// What happened so far and the reason: a limit, no answer, a fault in it, a status that is not the
/// end, or another sandbox than in the first round. After a limit nothing is sent, so no tool runs.
pub fn run(work: &Work, limits: Limits, by: &mut dyn Transport) -> Result<String, String> {
    limits.allow(0, 0)?;
    let (mut told, mut tokens, mut then) = (String::new(), 0_u64, work.then);
    let (mut request, mut sandbox) = (work.request(), None);
    let mut round = 0;
    loop {
        round += 1;
        let stop = |told: &str, reason: String| format!("{told}round {round}: {reason}");
        let answer = by.send(&request).and_then(|text| Answer::read(&text));
        let answer = answer.map_err(|e| stop(&told, e))?;
        let here = answer.environment_id.clone();
        if *sandbox.get_or_insert(here.clone()) != here {
            return Err(stop(&told, "another sandbox".to_string()));
        }
        let more = goes_on(&answer, then).map_err(|e| stop(&told, e))?;
        let used = answer.usage.total_tokens;
        let _ = writeln!(told, "round {round}: {:?}, {used} tokens", answer.status);
        told += &tell::said(&answer);
        if !more {
            return Ok(told);
        }
        tokens = tokens.saturating_add(used);
        let allowed = limits.allow(round, tokens);
        allowed.map_err(|reason| format!("{told}{reason}"))?;
        let input = input(&answer, &mut then, work.log);
        request = work.follow(&answer, &input);
        by.check(&request).map_err(|e| stop(&told, e))?;
        told += &tell::sent(&input);
    }
}
