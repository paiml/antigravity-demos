//! Two of the commands for an agent, over the Model Context Protocol. The rules and the texts are
//! those of the command line. The agent never names a file: the data file is set at the start.

use crate::{Answer, Fault, history, purge_before};
use serde_json::json;
use std::path::Path;
use workout_mcp::{Server, Tool, one};

/// Run a command on a data file that is there. The error is for the agent, on one line; `hint` says
/// what to send instead.
fn on(file: &str, hint: &str, command: impl Fn(&str) -> Answer) -> Result<String, String> {
    if !Path::new(file).is_file() {
        return Err(format!(
            "no data file {file} where this server was started: ask the person to set cwd or \
            WORKOUT_FILE in mcp_config.json"
        ));
    }
    let text = |fault: Fault| format!("{}: {hint}", fault.text.trim_end());
    command(file).map_err(text)
}

fn show(file: String) -> Tool {
    Tool {
        name: "show",
        description: "Show every session of one exercise, oldest first, by week. Changes nothing.",
        input: (
            "exercise",
            json!({"type": "string", "description": "Small letters, digits and -, as in bench-press"}),
        ),
        deletes: false,
        call: Box::new(move |sent| {
            let name = one(sent, "exercise", "bench-press")?;
            let hint = "write an exercise like bench-press";
            on(&file, hint, |file| history(name, false, file))
        }),
    }
}

fn purge(file: String) -> Tool {
    Tool {
        name: "purge",
        description: "Delete every session of every exercise before one date, for good. The day \
            itself is kept. Only when the person asked to delete and named the date.",
        input: (
            "before",
            json!({"type": "string", "description": "One date, as in 2026-03-05"}),
        ),
        deletes: true,
        call: Box::new(move |sent| {
            let date = one(sent, "before", "2026-03-05")?;
            let hint = "write a date like 2026-03-05";
            on(&file, hint, |file| purge_before(date, file))
        }),
    }
}

/// The server for this data file.
pub fn server(file: &str) -> Server {
    let tools = vec![show(file.to_string()), purge(file.to_string())];
    Server::new("workout", env!("CARGO_PKG_VERSION"), tools)
}
