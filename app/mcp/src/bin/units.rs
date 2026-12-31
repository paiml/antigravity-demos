//! `units`, a server for an agent. It is started by the agent and ends with its input.

fn main() -> std::io::Result<()> {
    workout_mcp::units::server().serve(std::io::stdin().lock(), std::io::stdout())
}
