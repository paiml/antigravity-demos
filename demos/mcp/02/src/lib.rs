//! A server that says which plates go on a bar of 20 kg.
//!
//! A tool is a name, a description, an input and a function. `app/mcp/src/units.rs` has one to
//! look at. The tests in `tests/server.rs` say which tool is missing here.

use workout_mcp::Server;

#[must_use]
pub fn server() -> Server {
    Server::new("plates", env!("CARGO_PKG_VERSION"), vec![])
}
