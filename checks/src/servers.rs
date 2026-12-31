//! The list of MCP servers of a project, `.agents/mcp_config.json`, by the form in Google's documents:
//! <https://antigravity.google/docs/mcp/>. It does not run `agy`, and it starts no server.

use crate::settings::{self, Said};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// A key that is not read here is an error, since it could say more about what is on.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Servers {
    pub mcp_servers: BTreeMap<String, Server>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Server {
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub cwd: Option<String>,
    #[serde(default)]
    pub disabled: bool,
    /// If it is there, only these tools are offered.
    pub enabled_tools: Option<Vec<String>>,
    #[serde(default)]
    pub disabled_tools: Vec<String>,
}

/// Read a list of servers.
///
/// # Errors
/// No such file, not JSON, or a key that is not known here.
pub fn read(path: &Path) -> Result<Servers, String> {
    let bad = |e: String| format!("{}: {e}", path.display());
    let text = fs::read_to_string(path).map_err(|e| bad(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| bad(e.to_string()))
}

impl Servers {
    /// Whether the agent is offered this tool, `server/tool`.
    ///
    /// # Errors
    /// Why it is not.
    pub fn offers(&self, target: &str) -> Result<(), String> {
        let (server, tool) = settings::tool_of(target)?;
        let found = self.mcp_servers.get(server);
        let server = found.ok_or_else(|| format!("no server {server}"))?;
        let has = |list: &[String]| list.iter().any(|t| t == tool);
        if server.disabled {
            return Err("the server is disabled".to_string());
        }
        if has(&server.disabled_tools) {
            return Err(format!("{tool} is in disabledTools"));
        }
        if server
            .enabled_tools
            .as_deref()
            .is_some_and(|list| !has(list))
        {
            return Err(format!("{tool} is not in enabledTools"));
        }
        Ok(())
    }
}

/// What the list of servers and the settings say about one tool, `server/tool`.
///
/// # Errors
/// A file that cannot be read, or a target that is not `server/tool`.
pub fn check(root: &Path, settings: &str, servers: &str, target: &str) -> Result<String, String> {
    let text = fs::read_to_string(root.join(settings)).map_err(|e| format!("{settings}: {e}"))?;
    let settings = settings::read(&text)?;
    settings::tool_of(target)?;
    if let Err(why) = read(&root.join(servers))?.offers(target) {
        return Ok(format!("servers: off, {why}\nnot offered to the agent"));
    }
    let said = settings.said_to_tool(target);
    let then = match said {
        Said::Allow(_) => "runs without a question",
        Said::Deny(_) => "not run",
        Said::Ask(_) | Said::Nothing => "a person is asked first",
    };
    Ok(format!("servers: on\n{}\n{then}", settings::text(&said)))
}
