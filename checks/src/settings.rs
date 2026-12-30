//! What a settings file of Antigravity says about one command, by the rules in Google's documents.
//!
//! This is our reading of the documents. It does not run `agy`, and it cannot say that `agy` obeys.
//! Where it cannot tell, it is red and does not guess.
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

/// What the rules say about a command, with the rule that says it.
#[derive(Debug, PartialEq, Eq)]
pub enum Said {
    Deny(String),
    Ask(String),
    Allow(String),
    Nothing,
}

/// Commands that run another command. Their rules are not read here.
const WRAPPERS: [&str; 9] = [
    "bash", "env", "eval", "exec", "nice", "nohup", "sh", "sudo", "timeout",
];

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

/// Whether `line` has only words and the signs of a chain. Quotes, variables and the like are not
/// read here.
fn readable(line: &str) -> bool {
    let line = line.replace("&&", "");
    !line.contains(|c| "&$`(){}'\"\\*?\n".contains(c))
}

/// The words of one command, without `WORKOUT_FILE=` in front. None if it runs another command or
/// sets another variable.
fn plain(part: &str) -> Option<Vec<&str>> {
    let ours = |w: &&str| w.starts_with("WORKOUT_FILE=");
    let words: Vec<&str> = part.split_whitespace().skip_while(ours).collect();
    let first = words.first().copied().unwrap_or_default();
    (!WRAPPERS.contains(&first) && !first.contains('=')).then_some(words)
}

/// The commands of a chain, each as its words.
fn commands(line: &str) -> Result<Vec<Vec<&str>>, String> {
    let parts = line.split(['&', '|', ';']).map(plain);
    let all: Option<Vec<Vec<&str>>> = parts.collect();
    let mut all = all
        .filter(|_| readable(line))
        .ok_or_else(|| format!("the rules for this command are not read here: {line}"))?;
    all.retain(|words| !words.is_empty());
    Ok(all)
}

impl Settings {
    /// Deny goes before ask, and ask before allow. One command of a chain is enough to deny or to
    /// ask; to allow, each needs a rule.
    ///
    /// # Errors
    /// A command in a form that is not read here.
    pub fn said(&self, line: &str) -> Result<Said, String> {
        let Permissions { deny, ask, allow } = &self.permissions;
        if [deny, ask, allow].into_iter().all(Vec::is_empty) {
            return Ok(Said::Nothing);
        }
        let commands = commands(line)?;
        let hit = |rules: &[String], command: &Vec<&str>| {
            let fits = |r: &&String| words(r).is_some_and(|w| command.starts_with(&w));
            rules.iter().find(fits).cloned()
        };
        let any = |rules: &[String]| commands.iter().find_map(|c| hit(rules, c));
        if let Some(rule) = any(deny) {
            return Ok(Said::Deny(rule));
        }
        if let Some(rule) = any(ask) {
            return Ok(Said::Ask(rule));
        }
        let all: Option<Vec<String>> = commands.iter().map(|c| hit(allow, c)).collect();
        let first = all.and_then(|rules| rules.into_iter().next());
        Ok(first.map_or(Said::Nothing, Said::Allow))
    }
}
