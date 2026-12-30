//! A hook for Antigravity. It is asked before each command that the agent wants to run.

use serde::Deserialize;

/// The parts of the input that matter here. Antigravity sends more.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Call {
    tool_call: ToolCall,
}

#[derive(Deserialize)]
struct ToolCall {
    args: Args,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Args {
    command_line: String,
}

/// The command that the agent wants to run.
fn command(input: &str) -> Result<String, serde_json::Error> {
    let call: Call = serde_json::from_str(input)?;
    Ok(call.tool_call.args.command_line)
}

/// The answer to one call, as JSON. `{}` means: no objection.
#[must_use]
pub fn answer(input: &str) -> String {
    match command(input) {
        // To do: answer deny when the command is `workout purge`, however it is written.
        Ok(_) => "{}".to_string(),
        // To do: a call that cannot be read must not go through.
        Err(_) => "{}".to_string(),
    }
}
