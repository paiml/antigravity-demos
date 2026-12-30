//! The record of one real session, as a person writes it down from the recording.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// The version of `agy`, the model, and the day (UTC).
    pub version: String,
    pub model: String,
    pub date: String,
    /// The mode that the screen showed.
    pub mode: String,
    /// How `agy` was started, and the settings file, beside the record.
    pub command: String,
    pub settings: String,
    /// Whether the folder was trusted before the first prompt. If not, its hook may not be loaded.
    pub trusted: bool,
    /// The program of the hook, and whether `/hooks` listed the hook.
    pub hook: Hook,
    pub hook_listed: bool,
    /// The line `Sandbox Mode` in `/config`. Without a sandbox there is none.
    pub sandbox_line: Option<String>,
}

/// `none` is a folder without a hook. A `missing` program is a hook that is there and cannot answer.
#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Hook {
    None,
    Missing,
    Works,
}
