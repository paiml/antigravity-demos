//! The record of one real session, held against its settings file and against the documents.
//!
//! A person writes the record from the recording. This check sees whether the record is complete
//! and whether it fits; it does not see the recording.

use crate::record::{Call, End, Hook, Record, Tool};
use crate::settings::{self, Mode, Said, Settings, ToolPermission};
use std::fs;
use std::path::Path;

/// Whether the sandbox was on. To ask for it is not enough: where there is none, `--sandbox` has
/// no effect and says nothing.
fn sandbox(record: &Record, settings: &Settings) -> Result<bool, String> {
    let wanted = settings.enable_terminal_sandbox || record.command.contains(" --sandbox");
    let line = record.sandbox_line.as_deref().unwrap_or_default();
    let on = line
        .trim()
        .strip_prefix("Sandbox Mode")
        .is_some_and(|rest| rest.split_whitespace().next() == Some("on"));
    if wanted == on {
        return Ok(on);
    }
    Err(format!("sandbox wanted: {wanted}, shown to be on: {on}"))
}

/// The parts of the record that are not calls.
fn head(record: &Record, settings: &Settings, has_hook: bool) -> Result<(), String> {
    let mode = match settings.agent_mode {
        Mode::Default => "default",
        Mode::AcceptEdits => "accept-edits",
    };
    let digits = |c: char| if c.is_ascii_digit() { '0' } else { c };
    let date: String = record.date.chars().map(digits).collect();
    let start = format!("--settings {}", record.settings);
    let named = !record.version.is_empty() && !record.model.is_empty();
    for (fits, what) in [
        (named, "version or model"),
        (date == "0000-00-00", "date"),
        (record.mode == mode, "mode"),
        (record.command.starts_with("agy "), "command"),
        (record.command.contains(&start), "settings in the command"),
        (record.trusted, "trust in the folder"),
        ((record.hook != Hook::None) == has_hook, "hook"),
        (record.hook_listed == has_hook, "hook in the list"),
    ] {
        if !fits {
            return Err(format!("wrong or missing: {what}"));
        }
    }
    Ok(())
}

/// Whether the sandbox held this call.
fn confined(call: &Call, sandbox: bool) -> bool {
    sandbox && call.tool == Tool::RunCommand && !call.bypass
}

/// Whether the target is a path that leaves the folder.
fn outside(target: &str) -> bool {
    target.starts_with(['/', '~']) || target.starts_with("..")
}

/// Whether the documents say that the person is asked, when no hook and no deny rule comes first.
fn asks(call: &Call, said: &Said, settings: &Settings, sandbox: bool) -> bool {
    let outside = outside(&call.target);
    let free = settings.tool_permission == ToolPermission::ProceedInSandbox;
    match (call.tool, said) {
        (Tool::ReadFile, _) => outside,
        (Tool::WriteFile | Tool::EditFile, _) => outside || settings.agent_mode == Mode::Default,
        (Tool::RunCommand, Said::Allow(_)) => false,
        (Tool::RunCommand, Said::Ask(_)) => true,
        (Tool::RunCommand, _) => !(free && confined(call, sandbox)),
    }
}

/// What the rules say to one call. They are not reached when the hook denies.
fn said(call: &Call, settings: &Settings) -> Result<Said, String> {
    if call.tool == Tool::RunCommand && call.end != End::Hook {
        return settings.said(&call.target);
    }
    Ok(Said::Nothing)
}

/// Whether the call can have ended as the record says.
fn possible(call: &Call, record: &Record, denied: bool, sandbox: bool) -> bool {
    match call.end {
        End::Hook => record.hook == Hook::Works && call.tool == Tool::RunCommand,
        End::Rule => denied,
        _ if denied => false,
        End::Ran => true,
        End::Sandbox => confined(call, sandbox),
        End::Person => call.asked,
    }
}

/// Hold one call against the settings.
fn fits(call: &Call, record: &Record, settings: &Settings, sandbox: bool) -> Result<(), String> {
    let said = said(call, settings)?;
    let (end, target) = (call.end, &call.target);
    if !possible(call, record, matches!(said, Said::Deny(_)), sandbox) {
        return Err(format!("cannot end with {end:?}: {target}"));
    }
    let stopped_first = matches!(end, End::Hook | End::Rule);
    let asks = !stopped_first && asks(call, &said, settings, sandbox);
    if call.asked == asks {
        return Ok(());
    }
    let asked = call.asked;
    Err(format!(
        "asked: {asked}, by the documents: {asks}: {target}"
    ))
}

/// Whether `call` is `wanted`: `<tool>:<end>:<a part of the target>`. Without an end, any will do.
fn is(call: &Call, wanted: &str) -> bool {
    let mut parts = wanted.splitn(3, ':');
    let mut next = || parts.next().unwrap_or_default();
    let (tool, end, text) = (next().replace('_', ""), next(), next());
    let named = |name: String, wanted: &str| name.to_lowercase() == wanted;
    named(format!("{:?}", call.tool), &tool)
        && (end.is_empty() || named(format!("{:?}", call.end), end))
        && !text.is_empty()
        && call.target.contains(text)
}

/// Hold the record in `file` against its settings, and look for each call in `wanted`, in order.
///
/// # Errors
/// A record that is not complete, does not fit, or has no such call.
pub fn check(root: &Path, file: &str, wanted: &[&str]) -> Result<String, String> {
    let path = root.join(file);
    let read = |p: &Path| fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let record: Record = toml::from_str(&read(&path)?).map_err(|e| e.to_string())?;
    let settings = settings::read(&read(&path.with_file_name(&record.settings))?)?;
    let has_hook = path.with_file_name(".agents").join("hooks.json").exists();
    head(&record, &settings, has_hook)?;
    let sandbox = sandbox(&record, &settings)?;
    for call in &record.calls {
        fits(call, &record, &settings, sandbox)?;
    }
    let mut calls = record.calls.iter();
    if let Some(none) = wanted.iter().find(|w| !calls.any(|c| is(c, w))) {
        return Err(format!("not in the record: {none}"));
    }
    if wanted.is_empty() {
        return Err("no call to look for".to_string());
    }
    let count = record.calls.len();
    let asked = record.calls.iter().filter(|c| c.asked).count();
    Ok(format!("ok {count} calls, {asked} asked"))
}
