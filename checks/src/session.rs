//! The record of one real session, held against its settings file and against the documents.
//!
//! A person writes the record from the recording. This check sees whether the record is complete
//! and whether it fits; it does not see the recording.

use crate::record::{Hook, Record};
use crate::settings::{self, Mode, Settings};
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

/// Hold the record in `file` against its settings.
///
/// # Errors
/// A record that is not complete or does not fit.
pub fn check(root: &Path, file: &str) -> Result<String, String> {
    let path = root.join(file);
    let read = |p: &Path| fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let record: Record = toml::from_str(&read(&path)?).map_err(|e| e.to_string())?;
    let settings = settings::read(&read(&path.with_file_name(&record.settings))?)?;
    let has_hook = path.with_file_name(".agents").join("hooks.json").exists();
    head(&record, &settings, has_hook)?;
    let on = sandbox(&record, &settings)?;
    Ok(format!("ok, sandbox on: {on}"))
}
