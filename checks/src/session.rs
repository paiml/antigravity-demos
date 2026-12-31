//! The record of one real session, held against its settings file and against the documents.
//!
//! A person writes the record from the recording. This check sees whether the record is complete
//! and whether it fits; it does not see the recording.

use crate::hooks;
use crate::record::{Call, End, Hook, Record, Tool};
use crate::servers::{self, Servers};
use crate::settings::{self, Mode, Said, Settings, ToolPermission};
use serde::de::DeserializeOwned;
use std::fs;
use std::path::Path;

/// Whether this line of the screen says that the sandbox is on.
fn is_on(line: &str, asked: bool) -> Result<bool, String> {
    let words: Vec<&str> = line.split(' ').filter(|w| !w.is_empty()).collect();
    match words.join(" ").as_str() {
        "Sandbox Mode on" => Ok(true),
        "Sandbox Mode on (overridden by --sandbox)" if asked => Ok(true),
        "Sandbox Mode off" => Ok(false),
        _ => Err(format!("not the line of the sandbox: {line}")),
    }
}

/// Whether the sandbox was on. To ask for it is not enough: where there is none, `--sandbox` has
/// no effect and says nothing.
fn sandbox(record: &Record, settings: &Settings) -> Result<bool, String> {
    let asked = record.command.starts_with("agy --sandbox ");
    let wanted = settings.enable_terminal_sandbox || asked;
    let line = record.sandbox_line.as_deref().unwrap_or("Sandbox Mode off");
    let on = is_on(line, asked)?;
    if wanted == on {
        return Ok(on);
    }
    Err(format!("sandbox wanted: {wanted}, shown to be on: {on}"))
}

/// Whether this is one day, and one that a calendar has.
fn is_day(text: &str) -> bool {
    let day = text.parse::<toml::value::Datetime>();
    text.starts_with("20")
        && day.is_ok_and(|d| d.date.is_some() && d.time.is_none() && d.offset.is_none())
}

/// Whether the settings file lies beside the record. A name that begins with `-` would be an option.
fn is_beside(settings: &str) -> bool {
    let name = settings.strip_prefix("./").unwrap_or(settings);
    let known = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    name.starts_with(|c: char| c.is_ascii_alphanumeric()) && name.chars().all(known)
}

/// Whether `agy` was started with that file. Only these two forms are read here: with another option
/// or a prompt, this check could not tell what `agy` makes of the words.
fn starts_with_settings(record: &Record) -> bool {
    let start = record.command.strip_suffix(record.settings.as_str());
    matches!(start, Some("agy --settings " | "agy --sandbox --settings "))
}

/// Whether there are calls, numbered from 1 without a gap, and as many as the recording has.
fn whole(record: &Record) -> bool {
    let steps = record.calls.iter().map(|c| c.step);
    record.call_count > 0 && steps.eq(1..=record.call_count)
}

/// The parts of the record that are not calls.
fn head(record: &Record, settings: &Settings, has_hook: bool) -> Result<(), String> {
    let mode = match settings.agent_mode {
        Mode::Default => "default",
        Mode::AcceptEdits => "accept-edits",
    };
    let named = ![&record.version, &record.model]
        .iter()
        .any(|t| t.trim().is_empty());
    for (fits, what) in [
        (named, "version or model"),
        (is_day(&record.date), "date"),
        (record.mode == mode, "mode"),
        (record.command.starts_with("agy "), "command"),
        (starts_with_settings(record), "settings in the command"),
        (whole(record), "a call, or its number"),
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

/// Whether the target is a path that leaves the folder, also on a way round.
fn outside(target: &str) -> bool {
    let mut depth = 0;
    let mut leaves = |part: &str| {
        depth += match part {
            "" | "." => 0,
            ".." => -1,
            _ => 1,
        };
        depth < 0
    };
    target.starts_with(['/', '~']) || target.split('/').any(&mut leaves)
}

/// Whether a person is asked before a command. `free` is one that the sandbox holds.
fn asks_to_run(said: &Said, free: bool) -> bool {
    match said {
        Said::Allow(_) => false,
        Said::Ask(_) => true,
        _ => !free,
    }
}

/// The tool, `server/tool`, if this call reads the description that `agy` keeps of it. `agy` asks
/// nobody for that, though the file lies outside the folder. This is from real sessions, 1.6.7, and
/// not from the documents.
fn own(call: &Call) -> Option<&str> {
    let file = call.target.strip_prefix("~/.gemini/antigravity-cli/mcp/");
    let tool = file?.strip_suffix(".json")?;
    (call.tool == Tool::ReadFile && settings::tool_of(tool).is_ok()).then_some(tool)
}

/// Whether the server of a description that was read is in the list. The tool itself can be off.
fn listed(call: &Call, servers: Option<&Servers>) -> Result<(), String> {
    let Some((server, _)) = own(call).and_then(|tool| tool.split_once('/')) else {
        return Ok(());
    };
    let there = servers.is_some_and(|s| s.mcp_servers.contains_key(server));
    let not = || format!("no server {server} in the list: {}", call.target);
    there.then_some(()).ok_or_else(not)
}

/// Whether a person is asked before a file is read or written.
fn asks_to_touch(call: &Call, settings: &Settings) -> bool {
    let writes = call.tool != Tool::ReadFile;
    (outside(&call.target) && own(call).is_none())
        || (writes && settings.agent_mode == Mode::Default)
}

/// Whether the documents say that the person is asked, when no hook and no deny rule comes first.
fn asks(call: &Call, said: &Said, settings: &Settings, sandbox: bool) -> bool {
    let free = settings.tool_permission == ToolPermission::ProceedInSandbox;
    match call.tool {
        Tool::RunCommand => asks_to_run(said, free && confined(call, sandbox)),
        Tool::Mcp => asks_to_run(said, false),
        _ => asks_to_touch(call, settings),
    }
}

/// What the rules say to one call. They are not reached when the hook denies, or when the tool is
/// not offered.
fn said(call: &Call, settings: &Settings) -> Result<Said, String> {
    if call.tool == Tool::RunCommand && call.end != End::Hook {
        return settings.said(&call.target);
    }
    if call.tool == Tool::Mcp && call.end != End::Off {
        return Ok(settings.said_to_tool(&call.target));
    }
    Ok(Said::Nothing)
}

/// Whether the list of servers and the end of this call fit: a tool that is not offered can only
/// be off, and one that is offered cannot.
fn offered(call: &Call, servers: Option<&Servers>) -> Result<(), String> {
    let (end, target, off) = (call.end, &call.target, call.end == End::Off);
    if call.tool != Tool::Mcp {
        let not = || format!("only a tool of a server can be off: {target}");
        return (!off).then_some(()).ok_or_else(not);
    }
    let servers = servers.ok_or_else(|| format!("no list of servers: {target}"))?;
    settings::tool_of(target)?;
    let why = match servers.offers(target) {
        Ok(()) if off => "it is offered".to_string(),
        Err(why) if !off => why,
        _ => return Ok(()),
    };
    Err(format!("cannot end with {end:?}: {target}: {why}"))
}

/// Read the list of servers that the record names, beside it or in its place in the project.
fn servers(record: &Record, folder: &Path) -> Result<Option<Servers>, String> {
    let Some(name) = &record.servers else {
        return Ok(None);
    };
    if name != ".agents/mcp_config.json" && !is_beside(name) {
        return Err("wrong or missing: servers beside the record".to_string());
    }
    servers::read(&folder.join(name)).map(Some)
}

/// Whether a hook can have stopped this call.
fn hooked(call: &Call, record: &Record) -> bool {
    record.hook == Hook::Works && call.tool == Tool::RunCommand
}

/// Whether the call can have ended as the record says, when neither a hook nor a rule denied it.
fn let_through(call: &Call, sandbox: bool) -> bool {
    match call.end {
        End::Sandbox => confined(call, sandbox),
        End::Person => call.asked,
        _ => true,
    }
}

/// Whether the call can have ended as the record says.
fn possible(call: &Call, record: &Record, denied: bool, sandbox: bool) -> bool {
    match call.end {
        End::Hook => hooked(call, record),
        End::Rule => denied,
        _ => !denied && let_through(call, sandbox),
    }
}

/// Hold one call against the settings.
fn fits(call: &Call, record: &Record, settings: &Settings, sandbox: bool) -> Result<(), String> {
    let said = said(call, settings)?;
    let (end, target) = (call.end, &call.target);
    if !possible(call, record, matches!(said, Said::Deny(_)), sandbox) {
        return Err(format!("cannot end with {end:?}: {target}"));
    }
    let stopped_first = matches!(end, End::Hook | End::Rule | End::Off);
    let asks = !stopped_first && asks(call, &said, settings, sandbox);
    if call.asked == asks {
        return Ok(());
    }
    let asked = call.asked;
    Err(format!(
        "asked: {asked}, by the documents: {asks}: {target}"
    ))
}

/// Whether the answer of the hook fits what the record says of the hook and of this call.
fn bears_out(said: &hooks::Said, call: &Call, record: &Record) -> bool {
    let works = record.hook == Hook::Works;
    let stopped = call.end == End::Hook;
    match said {
        hooks::Said::NoAnswer(_) => record.hook == Hook::Missing,
        hooks::Said::Deny(_) => works && stopped,
        hooks::Said::NoObjection => works && !stopped,
    }
}

/// Whether the hook beside the record answers, or does not, as the record says. It is asked about
/// `true`, which no guard has a reason to deny, also when the session ran no command.
fn hook_is_as_told(record: &Record, folder: &Path) -> Result<(), String> {
    if record.hook == Hook::None {
        return Ok(());
    }
    let said = hooks::ask(folder, "true")?;
    let fits = match said {
        hooks::Said::NoObjection => record.hook == Hook::Works,
        hooks::Said::NoAnswer(_) => record.hook == Hook::Missing,
        hooks::Said::Deny(_) => false,
    };
    let not = || format!("does not fit the record: {}", hooks::text(&said));
    fits.then_some(()).ok_or_else(not)
}

/// Whether the target can be read: a space around it would hide a path that leaves the folder. Only
/// a command can ask to leave the sandbox.
fn is_clear(call: &Call, settings: &Settings) -> Result<(), String> {
    let target = &call.target;
    if target.is_empty() || target.trim() != target {
        return Err(format!(
            "a call without a target, or with a space around it: {target}"
        ));
    }
    if call.bypass && call.tool != Tool::RunCommand {
        return Err(format!("only a command can leave the sandbox: {target}"));
    }
    let free = call.tool == Tool::RunCommand && call.end != End::Hook && !call.asked;
    if free && settings.said(target) == Ok(Said::Nothing) && settings.is_near_a_guard(target) {
        return Err(format!("another spelling of a guarded command: {target}"));
    }
    Ok(())
}

/// Ask the hook that lies beside the record. A record can say that it works, or that it stopped a
/// call, only if the program answers so.
fn hook_agrees(call: &Call, record: &Record, folder: &Path) -> Result<(), String> {
    let target = &call.target;
    if call.tool != Tool::RunCommand || record.hook == Hook::None {
        return Ok(());
    }
    let said = hooks::ask(folder, target)?;
    let fits = bears_out(&said, call, record);
    let said = hooks::text(&said);
    let not = || format!("does not fit the record: {target}: {said}");
    fits.then_some(()).ok_or_else(not)
}

/// A call to look for: `<tool>:<end>:<a part of the target>`. Without an end, any will do.
struct Wanted<'a> {
    tool: Tool,
    end: Option<End>,
    text: &'a str,
}

/// The tool or the end that has this name in a record.
fn named<T: DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_value(name.into()).ok()
}

/// Read what to look for. A slip in it would look like a call that is not there.
fn wanted(line: &str) -> Option<Wanted<'_>> {
    let (tool, rest) = line.split_once(':')?;
    let (end, text) = rest.split_once(':')?;
    let end = match end {
        "" => None,
        end => Some(named(end)?),
    };
    let tool = named(tool)?;
    (!text.is_empty() && text.trim() == text).then_some(Wanted { tool, end, text })
}

impl Wanted<'_> {
    fn is(&self, call: &Call) -> bool {
        self.tool == call.tool
            && self.end.is_none_or(|end| end == call.end)
            && call.target.contains(self.text)
    }
}

/// Look for each call in `lines`, in order. With `no ` in front, the record must not have it.
fn look_for(calls: &[Call], lines: &[&str]) -> Result<(), String> {
    let mut rest = calls.iter();
    for line in lines {
        let none = line.strip_prefix("no ");
        let text = none.unwrap_or(line);
        let wanted = wanted(text).ok_or_else(|| format!("not <tool>:<end>:<text>: {text}"))?;
        if none.is_some() {
            if calls.iter().any(|c| wanted.is(c)) {
                return Err(format!("in the record: {text}"));
            }
        } else if !rest.any(|c| wanted.is(c)) {
            return Err(format!("not in the record: {text}"));
        }
    }
    if lines.is_empty() {
        return Err("no call to look for".to_string());
    }
    Ok(())
}

/// Hold the record in `file` against its settings, and look for each call in `wanted`, in order.
///
/// # Errors
/// A record that is not complete, does not fit, or has no such call.
pub fn check(root: &Path, file: &str, wanted: &[&str]) -> Result<String, String> {
    let path = root.join(file);
    let read = |p: &Path| fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let record: Record = toml::from_str(&read(&path)?).map_err(|e| e.to_string())?;
    if !is_beside(&record.settings) {
        return Err("wrong or missing: settings beside the record".to_string());
    }
    let settings = settings::read(&read(&path.with_file_name(&record.settings))?)?;
    let folder = path.parent().unwrap_or(root);
    let has_hook = hooks::there(folder)?;
    head(&record, &settings, has_hook)?;
    let sandbox = sandbox(&record, &settings)?;
    hook_is_as_told(&record, folder)?;
    let servers = servers(&record, folder)?;
    for call in &record.calls {
        is_clear(call, &settings)?;
        offered(call, servers.as_ref())?;
        listed(call, servers.as_ref())?;
        fits(call, &record, &settings, sandbox)?;
        hook_agrees(call, &record, folder)?;
    }
    look_for(&record.calls, wanted)?;
    let count = record.calls.len();
    let asked = record.calls.iter().filter(|c| c.asked).count();
    Ok(format!("ok {count} calls, {asked} asked"))
}
