//! A hook of Antigravity, tried without Antigravity: read `hooks.json`, give its program the input
//! that Google's documents describe, and read the answer by their rules.
//!
//! This shows what the program answers. That `agy` asks it, only a session can show.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// One hook in `hooks.json`. A key that is not known here is an error: a hook with a slip of the
/// pen in it guards nothing, and nobody is told.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hook {
    #[serde(rename = "PreToolUse")]
    before: Vec<Group>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    matcher: String,
    hooks: Vec<Handler>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Handler {
    #[serde(rename = "type")]
    kind: String,
    command: String,
    timeout: u32,
}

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

/// The one command in front of `run_command`, and its time in seconds.
fn handler(text: &str) -> Result<Handler, String> {
    let file: BTreeMap<String, Hook> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let groups = file.into_values().flat_map(|hook| hook.before);
    let mut handlers = groups
        .filter(|g| g.matcher == "run_command")
        .flat_map(|g| g.hooks);
    match (handlers.next(), handlers.next()) {
        (Some(one), None) if one.kind == "command" && one.timeout > 0 => Ok(one),
        _ => Err("not one command in front of run_command".to_string()),
    }
}

/// The input when the agent wants to run `line`. The fields are those of the documents; the values
/// that only a session has are made up.
fn call(line: &str) -> String {
    serde_json::json!({
        "hookEventName": "PreToolUse",
        "stepIdx": 1,
        "cwd": "/workspace/project",
        "workspacePaths": ["/workspace/project"],
        "toolCall": {
            "id": "call_01",
            "name": "run_command",
            "args": { "CommandLine": line, "WaitMsBeforeAsync": 5000 }
        }
    })
    .to_string()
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

/// Ask the hook of the workspace `folder` about the command `line`. The program starts in
/// `.agents/`, where `hooks.json` lies.
///
/// # Errors
/// No `hooks.json`, not the known form, or no shell to start the program with.
pub fn ask(folder: &Path, line: &str) -> Result<Said, String> {
    let agents = folder.join(".agents");
    let failed = |e: std::io::Error| format!("{}: {e}", agents.display());
    let handler = handler(&fs::read_to_string(agents.join("hooks.json")).map_err(failed)?)?;
    let mut program = Command::new("timeout")
        .args([&handler.timeout.to_string(), "sh", "-c", &handler.command])
        .current_dir(&agents)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(failed)?;
    if let Some(mut input) = program.stdin.take() {
        // A program that is missing reads nothing. Its exit code tells, not this.
        input.write_all(call(line).as_bytes()).ok();
    }
    let done = program.wait_with_output().map_err(failed)?;
    Ok(read(done.status.code(), &done.stdout))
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
