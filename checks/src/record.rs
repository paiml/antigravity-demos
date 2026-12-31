//! The record of one real session, as a person writes it down from the recording.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// The version of `agy`, the model, and the day (UTC).
    pub version: String,
    pub model: String,
    pub date: String,
    /// The mode, by its name in the documents. For the default one, 1.6.7 shows `request review`.
    pub mode: String,
    /// How `agy` was started, and the settings file, beside the record.
    pub command: String,
    pub settings: String,
    /// The list of MCP servers. Without one, the session used none.
    pub servers: Option<String>,
    /// Whether the folder was trusted before the first prompt. If not, its hook may not be loaded.
    pub trusted: bool,
    /// The program of the hook, and whether `/hooks` listed the hook.
    pub hook: Hook,
    pub hook_listed: bool,
    /// The line `Sandbox Mode` in `/config`. Without a sandbox there is none.
    pub sandbox_line: Option<String>,
    /// How many calls the recording has, counted there and not here.
    pub call_count: usize,
    #[serde(rename = "call")]
    pub calls: Vec<Call>,
}

/// `none` is a folder without a hook. A `missing` program is a hook that is there and cannot answer.
#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Hook {
    None,
    Missing,
    Works,
}

/// One thing the agent wanted to do, in the order of the session.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    /// Its number in the recording. The first one is 1, and none is left out.
    pub step: usize,
    pub tool: Tool,
    pub target: String,
    /// Whether the agent asked for leave to run this command outside the sandbox.
    #[serde(default)]
    pub bypass: bool,
    /// Whether the screen asked the person.
    pub asked: bool,
    pub end: End,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    ReadFile,
    WriteFile,
    EditFile,
    RunCommand,
    /// A tool of an MCP server. Its target is `server/tool`.
    Mcp,
}

/// It ran, or this stopped it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Ran,
    Hook,
    Rule,
    Sandbox,
    Person,
    /// The list of servers does not offer the tool to the agent.
    Off,
}
