//! `steps.toml` says what is typed in a demo. A key that is not known here is an error, not skipped.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demo {
    pub schema_version: u32,
    pub demo: String,
    pub tier: String,
    pub environment: Environment,
    #[serde(rename = "step")]
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    pub image: Option<String>,
    pub network: String,
    pub network_reason: Option<String>,
    pub workdir: String,
    pub cols: u32,
    pub rows: u32,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

/// One command line, the exit code it must have, and how long it may take.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub kind: Kind,
    #[serde(rename = "type")]
    pub line: String,
    pub exit: i32,
    pub timeout_s: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Run,
}

/// Read the steps of the demo `name`.
///
/// # Errors
/// Not the known form, another demo's name, a command of more than one line, or no step.
pub fn read(text: &str, name: &str) -> Result<Demo, String> {
    let demo: Demo = toml::from_str(text).map_err(|e| e.to_string())?;
    if demo.schema_version != 1 || demo.demo != name {
        return Err(format!("not version 1 of {name}"));
    }
    if demo.steps.is_empty() {
        return Err("no step".to_string());
    }
    match demo
        .steps
        .iter()
        .find(|s| s.line.trim().is_empty() || s.line.contains('\n'))
    {
        Some(step) => Err(format!("step {}: not one command line", step.id)),
        None => Ok(demo),
    }
}
