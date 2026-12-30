//! `steps.toml` says what is typed in a demo. A key that is not known here is an error, not skipped.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Component, Path};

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
    /// `none`, or `full` with a reason. It is said for the reader; nothing here shuts the network.
    pub network: Network,
    pub network_reason: Option<String>,
    pub workdir: String,
    pub cols: u32,
    pub rows: u32,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Network {
    None,
    Full,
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

/// Whether a demo may set this name. Those that choose the programs, or that the check sets itself,
/// it may not: with another `PATH` the time limit would be a program of the demo.
fn free(name: &str) -> bool {
    let ours = ["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "TMPDIR", "ENV"];
    let kinds = ["BASH_", "LD_", "DYLD_", "GIT_"];
    !ours.contains(&name) && !kinds.iter().any(|k| name.starts_with(k))
}

/// What is wrong with the place: a folder outside the copy, a name that is not free, or a network
/// without a reason.
fn place(place: &Environment) -> Option<&'static str> {
    let inside = |part| matches!(part, Component::Normal(_) | Component::CurDir);
    if !Path::new(&place.workdir).components().all(inside) {
        return Some("workdir is not inside the repository");
    }
    if !place.env.keys().all(|name| free(name)) {
        return Some("env sets a name that is not free");
    }
    let reason = place.network_reason.as_deref().unwrap_or_default().trim();
    (place.network == Network::Full && reason.is_empty()).then_some("a network without a reason")
}

/// What is wrong with a step. The program `timeout` takes 0 for no limit at all.
fn fault(step: &Step) -> Option<&'static str> {
    if step.line.trim().is_empty() || step.line.contains('\n') {
        return Some("not one command line");
    }
    (step.timeout_s == 0).then_some("no time limit")
}

/// Read the steps of the demo `name`.
///
/// # Errors
/// Not the known form, another demo's name, a place or a step with a fault, or no step.
pub fn read(text: &str, name: &str) -> Result<Demo, String> {
    let demo: Demo = toml::from_str(text).map_err(|e| e.to_string())?;
    if demo.schema_version != 1 || demo.demo != name {
        return Err(format!("not version 1 of {name}"));
    }
    if demo.steps.is_empty() {
        return Err("no step".to_string());
    }
    if let Some(fault) = place(&demo.environment) {
        return Err(fault.to_string());
    }
    match demo.steps.iter().find_map(|s| Some((&s.id, fault(s)?))) {
        Some((id, fault)) => Err(format!("step {id}: {fault}")),
        None => Ok(demo),
    }
}
