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

/// Words that run another command, or that open a block. Their rules are not read here.
const WRAPPERS: [&str; 68] = [
    "!",
    ".",
    "alias",
    "ash",
    "bash",
    "builtin",
    "busybox",
    "bwrap",
    "case",
    "chroot",
    "command",
    "coproc",
    "csh",
    "dash",
    "declare",
    "do",
    "doas",
    "elif",
    "else",
    "entr",
    "env",
    "eval",
    "exec",
    "export",
    "find",
    "fish",
    "flock",
    "for",
    "function",
    "if",
    "ionice",
    "ksh",
    "local",
    "ltrace",
    "nice",
    "nohup",
    "nsenter",
    "parallel",
    "pkexec",
    "readonly",
    "runuser",
    "script",
    "select",
    "set",
    "setpriv",
    "setsid",
    "sh",
    "source",
    "ssh",
    "stdbuf",
    "strace",
    "su",
    "sudo",
    "systemd-run",
    "taskset",
    "tcsh",
    "then",
    "time",
    "timeout",
    "trap",
    "typeset",
    "unset",
    "unshare",
    "until",
    "watch",
    "while",
    "xargs",
    "zsh",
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
    let known = |c| is_plain(c) || c == ' ';
    let plain = !inside.trim().is_empty() && inside.chars().all(known);
    plain.then(|| inside.split_whitespace().collect())
}

/// The words of one command, without `WORKOUT_FILE=` in front. None if there is no word, or
/// if it runs another command or sets another variable.
fn plain(part: &str) -> Option<Vec<&str>> {
    let ours = |w: &&str| w.starts_with("WORKOUT_FILE=");
    let words: Vec<&str> = part.split_whitespace().skip_while(ours).collect();
    let first = words.first()?;
    let name = base(first);
    let known = !name.is_empty() && !first.contains('=') && !WRAPPERS.contains(&name);
    known.then_some(words)
}

/// A word without the folders in front of it.
fn base(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// Whether the words of a rule stand in a command in their order, with a folder in front of one or
/// with other words between them: `./workout -v purge` is near `workout purge`.
fn is_near(command: &[&str], rule: &[&str]) -> bool {
    let mut words = command.iter().map(|w| base(w));
    rule.iter().all(|r| words.any(|w| w == base(r)))
}

/// A sign that means only itself, in a shell and in a rule. Quotes, redirects, `$`, `*` and the
/// like are not read here.
pub(crate) fn is_plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_-./=,+@%".contains(c)
}

/// The commands of a chain, or nothing if one is in a form that is not read here.
fn commands(line: &str) -> Option<Vec<Vec<&str>>> {
    let known = |c| is_plain(c) || " \t|;".contains(c);
    if !line.replace("&&", "").chars().all(known) {
        return None;
    }
    let parts = line.split(';').flat_map(|p| p.split("&&"));
    let parts = parts.flat_map(|p| p.split("||"));
    parts.flat_map(|p| p.split('|')).map(plain).collect()
}

impl Settings {
    /// Whether the words of a deny rule stand in this line, in whatever form it is.
    #[must_use]
    pub fn names_a_denied(&self, line: &str) -> bool {
        let squeezed = line.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut rules = self.permissions.deny.iter().filter_map(|r| words(r));
        rules.any(|w| squeezed.contains(&w.join(" ")))
    }

    /// Whether this line has another spelling of a command that is denied or asked for. By the
    /// documents no rule fits it, but it may do the same.
    #[must_use]
    pub fn is_near_a_guard(&self, line: &str) -> bool {
        let Permissions { deny, ask, .. } = &self.permissions;
        let near = |c: &Vec<&str>| {
            let mut rules = deny.iter().chain(ask).filter_map(|r| words(r));
            rules.any(|w| is_near(c, &w))
        };
        commands(line).is_some_and(|all| all.iter().any(near))
    }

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
        let unclear = || format!("the rules for this command are not read here: {line}");
        let commands = commands(line).ok_or_else(unclear)?;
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
        // Behind another word, what is denied may still be what runs.
        let later = |c: &Vec<&str>| {
            let mut rules = deny.iter().chain(ask).filter_map(|r| words(r));
            rules.any(|w| c.windows(w.len()).any(|part| part == w))
        };
        if commands.iter().any(later) {
            return Err(unclear());
        }
        let all: Option<Vec<String>> = commands.iter().map(|c| hit(allow, c)).collect();
        let first = all.and_then(|rules| rules.into_iter().next());
        if first.is_some() && self.is_near_a_guard(line) {
            return Err(unclear());
        }
        Ok(first.map_or(Said::Nothing, Said::Allow))
    }
}

/// What to print about the rules.
#[must_use]
pub fn text(said: &Said) -> String {
    match said {
        Said::Deny(rule) => format!("rules: deny, by {rule}"),
        Said::Ask(rule) => format!("rules: ask, by {rule}"),
        Said::Allow(rule) => format!("rules: allow, by {rule}"),
        Said::Nothing => "rules: none for this".to_string(),
    }
}
