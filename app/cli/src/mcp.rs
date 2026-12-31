//! Two of the commands for an agent, over the Model Context Protocol. The rules and the texts are
//! those of the command line. The agent never names a file: the data file is set at the start.

use crate::{Fault, history, purge_before, read_log};
use serde_json::json;
use workout_core::Log;
use workout_mcp::{Server, Tool, one};

/// The log for an agent: the file must be there, since a wrong folder looks like an empty log.
fn there(file: &str) -> Result<Log, Fault> {
    let missing = "no data file where this server was started: ask the person to set cwd or \
        WORKOUT_FILE in mcp_config.json";
    read_log(file)?.ok_or_else(|| Fault::data(missing))
}

/// The error for the agent, on one line. `hint` says what to send instead, if what was sent is
/// wrong. A fault of the data does not say where the file is.
fn explain(fault: &Fault, hint: &str, file: &str) -> String {
    let text = fault.text.trim_end();
    if fault.code == 2 {
        return format!("{text}: {hint}");
    }
    text.replace(file, "the data file")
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
            history(name, false, &file, there).map_err(|fault| explain(&fault, hint, &file))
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
            purge_before(date, &file, there).map_err(|fault| explain(&fault, hint, &file))
        }),
    }
}

/// The server for this data file.
pub fn server(file: &str) -> Server {
    let tools = vec![show(file.to_string()), purge(file.to_string())];
    Server::new("workout", env!("CARGO_PKG_VERSION"), tools)
}
