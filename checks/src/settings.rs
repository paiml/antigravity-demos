//! A settings file of Antigravity, as far as the demos pin one. What is not known here is red.

use serde::Deserialize;

/// The settings that a demo pins. A key that is missing or not known here is an error: without
/// `agentMode`, for one, `agy` starts in another mode on another account.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Settings {
    pub agent_mode: Mode,
    pub tool_permission: ToolPermission,
    pub enable_terminal_sandbox: bool,
    #[serde(default)]
    permissions: Permissions,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Mode {
    #[serde(rename = "")]
    Default,
    #[serde(rename = "accept-edits")]
    AcceptEdits,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ToolPermission {
    RequestReview,
    ProceedInSandbox,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Permissions {
    deny: Vec<String>,
    ask: Vec<String>,
    allow: Vec<String>,
}

/// Read a settings file.
///
/// # Errors
/// Not JSON, a key or value that is not known here, or a rule other than `command(words)`.
pub fn read(text: &str) -> Result<Settings, String> {
    let settings: Settings = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let Permissions { deny, ask, allow } = &settings.permissions;
    for rule in [deny, ask, allow].into_iter().flatten() {
        words(rule).ok_or_else(|| format!("not a rule that is read here: {rule}"))?;
    }
    Ok(settings)
}

/// The words in `command(words)`. A pattern (`regex:`, `*`) is not read here.
fn words(rule: &str) -> Option<Vec<&str>> {
    let inside = rule.strip_prefix("command(")?.strip_suffix(')')?;
    let plain = !inside.trim().is_empty() && !inside.contains([':', '*', '(', ')']);
    plain.then(|| inside.split_whitespace().collect())
}
