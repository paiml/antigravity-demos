//! A hook of Antigravity, tried without Antigravity: read `hooks.json`, give its program the input
//! that Google's documents describe, and read the answer by their rules.
//!
//! This shows what the program answers. That `agy` asks it, only a session can show.

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Write};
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

/// What a program of a hook prints. `{}` has no objection. The documents know two more fields, which
/// change the command or the rules: an answer with one of them is not read here.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    /// `null` is not the same as left out, so it is an error.
    #[serde(default = "allow")]
    decision: String,
    #[serde(default)]
    reason: String,
}

fn allow() -> String {
    "allow".to_string()
}

/// What comes of asking the hook.
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    Deny(String),
    NoObjection,
    /// The program did not give an answer that counts. By the documents the call then goes on.
    NoAnswer(String),
}

/// Whether a shell can start this. A command that begins with `-` would be an option of the shell.
fn can_start(one: &Handler) -> bool {
    let command = one.command.trim();
    one.kind == "command" && one.timeout > 0 && !command.is_empty() && !command.starts_with('-')
}

/// The one command in front of `run_command`, and its time in seconds. There may be no second hook,
/// not for another tool either: it would run in a session and not here.
fn handler(text: &str) -> Result<Handler, String> {
    // A name that stands twice would be read as the last one, and nobody is told.
    if text.contains("\\u") || text.matches("\"PreToolUse\"").count() != 1 {
        return Err("not one PreToolUse".to_string());
    }
    let file: BTreeMap<String, Hook> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let group = only(file.into_values().collect()).and_then(|hook| only(hook.before));
    let one = group
        .filter(|g| g.matcher == "run_command")
        .and_then(|g| only(g.hooks));
    one.filter(can_start)
        .ok_or_else(|| "not one command in front of run_command".to_string())
}

/// The one thing in a list, if it is the only one.
fn only<T>(list: Vec<T>) -> Option<T> {
    <[T; 1]>::try_from(list).ok().map(|[one]| one)
}

/// Whether this name is taken, also by a link that leads nowhere.
fn is_there(file: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(file) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

/// Whether the workspace `folder` has a `hooks.json`.
///
/// # Errors
/// It cannot be looked at. That is not the same as no hook.
pub fn there(folder: &Path) -> Result<bool, String> {
    let agents = folder.join(".agents");
    if !is_there(&agents)? {
        return Ok(false);
    }
    fs::read_dir(&agents).map_err(|e| format!("{}: {e}", agents.display()))?;
    is_there(&agents.join("hooks.json"))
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
        "allow" => Said::NoObjection,
        other => Said::NoAnswer(format!("decision {other}")),
    }
}

/// The JSON object that the program printed, if it is one.
fn object(printed: &[u8]) -> Option<Value> {
    serde_json::from_slice(printed)
        .ok()
        .filter(Value::is_object)
}

/// Read what the program printed. Only exit 0 and a known decision count.
///
/// # Errors
/// An answer with a field that is not read here.
pub fn read(code: Option<i32>, printed: &[u8]) -> Result<Said, String> {
    let answer = match code {
        Some(0) => object(printed).ok_or_else(|| "not a JSON object".to_string()),
        Some(code) => Err(format!("exit {code}")),
        None => Err("a signal".to_string()),
    };
    let answer = match answer {
        Ok(answer) => serde_json::from_value(answer),
        Err(why) => return Ok(Said::NoAnswer(why)),
    };
    let unread = |e| format!("an answer that is not read here: {e}");
    answer.map(decided).map_err(unread)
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
    let mut input = program.stdin.take().ok_or("no input")?;
    // A program that is missing reads nothing. Its exit code tells, not this.
    input.write_all(call(line).as_bytes()).ok();
    drop(input);
    let done = program.wait_with_output().map_err(failed)?;
    read(done.status.code(), &done.stdout)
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
