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

/// Read what the program printed. Only exit 0 and a known decision count.
#[must_use]
pub fn read(code: Option<i32>, printed: &[u8]) -> Said {
    if code != Some(0) {
        let code = code.map_or("a signal".to_string(), |c| format!("exit {c}"));
        return Said::NoAnswer(code);
    }
    match serde_json::from_slice::<Answer>(printed) {
        Ok(Answer { decision, reason }) => match decision.as_str() {
            "deny" => Said::Deny(reason),
            "" | "allow" => Said::NoObjection,
            _ => Said::NoAnswer(format!("decision {decision}")),
        },
        Err(_) => Said::NoAnswer("not JSON".to_string()),
    }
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
