//! The answer of a hook of Antigravity, read by the rules in Google's documents.

use serde::Deserialize;

/// What a program of a hook prints. `{}` has no objection.
#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    decision: String,
    #[serde(default)]
    reason: String,
}

/// What comes of asking the hook.
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    Deny(String),
    NoObjection,
    /// The program did not give an answer that counts. By the documents the call then goes on.
    NoAnswer(String),
}

/// What an answer in the known form means.
fn decided(Answer { decision, reason }: Answer) -> Said {
    match decision.as_str() {
        "deny" => Said::Deny(reason),
        "" | "allow" => Said::NoObjection,
        _ => Said::NoAnswer(format!("decision {decision}")),
    }
}

/// Read what the program printed. Only exit 0 and a known decision count.
#[must_use]
pub fn read(code: Option<i32>, printed: &[u8]) -> Said {
    let answer = match code {
        Some(0) => serde_json::from_slice(printed).map_err(|_| "not JSON".to_string()),
        Some(code) => Err(format!("exit {code}")),
        None => Err("a signal".to_string()),
    };
    answer.map_or_else(Said::NoAnswer, decided)
}

/// What to print about an answer.
#[must_use]
pub fn text(said: &Said) -> String {
    match said {
        Said::Deny(reason) => format!("hook: deny, {reason}"),
        Said::NoObjection => "hook: no objection".to_string(),
        Said::NoAnswer(why) => format!("hook: no answer ({why}), so the call goes on"),
    }
}
