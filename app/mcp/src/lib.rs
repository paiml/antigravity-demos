//! A small server for the Model Context Protocol: one JSON message per line, in and out.
//!
//! It speaks version 2026-07-28, where each request names its version. A client that begins with
//! `initialize`, as was done before, gets 2025-11-25. It offers tools and nothing else.

pub mod message;
mod tool;
pub mod units;

use message::{Outcome, Problem, Request};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
pub use tool::{Tool, one};

pub const VERSION: &str = "2026-07-28";
pub const VERSION_BEFORE: &str = "2025-11-25";

pub struct Server {
    pub name: &'static str,
    pub version: &'static str,
    pub tools: Vec<Tool>,
    /// Whether the client began with `initialize`. Then its requests name no version.
    pub initialized: bool,
}

impl Server {
    #[must_use]
    pub fn new(name: &'static str, version: &'static str, tools: Vec<Tool>) -> Self {
        Self {
            name,
            version,
            tools,
            initialized: false,
        }
    }

    /// Answer each line until the input ends.
    ///
    /// # Errors
    /// The input cannot be read, or the output cannot be written.
    pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        for line in input.lines() {
            if let Some(answer) = self.answer(&line?) {
                writeln!(output, "{answer}")?;
                output.flush()?;
            }
        }
        Ok(())
    }

    /// The answer to one line. A notification has none.
    pub fn answer(&mut self, line: &str) -> Option<String> {
        let request = match Request::read(line) {
            Ok(request) => request,
            Err((id, problem)) => return Some(problem.reply(id.as_ref())),
        };
        let id = request.id.as_ref()?;
        Some(match self.handle(&request) {
            Ok(result) => message::reply(id, &self.signed(result)),
            Err(problem) => problem.reply(Some(id)),
        })
    }

    fn handle(&mut self, request: &Request) -> Outcome {
        if request.method == "initialize" {
            self.initialized = true;
            return Ok(
                json!({"protocolVersion": VERSION_BEFORE, "capabilities": {"tools": {}},
                "serverInfo": self.info()}),
            );
        }
        if self.initialized && request.method == "ping" {
            return Ok(json!({}));
        }
        if !self.initialized {
            request.fits_version()?;
        }
        self.run(request)
    }

    fn run(&self, request: &Request) -> Outcome {
        match request.method.as_str() {
            "server/discover" => Ok(json!({"supportedVersions": [VERSION],
                "capabilities": {"tools": {}}, "ttlMs": 0, "cacheScope": "private"})),
            "tools/list" => Ok(self.list()),
            "tools/call" => self.call(&request.params),
            other => Err(Problem::new(
                -32601,
                format!("no method {other}: send server/discover, tools/list or tools/call"),
            )),
        }
    }

    fn info(&self) -> Value {
        json!({"name": self.name, "version": self.version})
    }

    /// Every result says that it is whole, and which server it is from.
    fn signed(&self, mut result: Value) -> Value {
        result["resultType"] = json!("complete");
        result["_meta"] = json!({"io.modelcontextprotocol/serverInfo": self.info()});
        result
    }

    fn list(&self) -> Value {
        let tools: Vec<Value> = self.tools.iter().map(Tool::describe).collect();
        json!({"tools": tools, "ttlMs": 0, "cacheScope": "private"})
    }

    /// Call a tool. What the tool refuses is a result too: the agent reads it and can do better.
    fn call(&self, params: &Value) -> Outcome {
        let name = params["name"].as_str().unwrap_or_default();
        let Some(tool) = self.tools.iter().find(|t| t.name == name) else {
            let names: Vec<&str> = self.tools.iter().map(|t| t.name).collect();
            let text = format!("no tool {name:?}: the tools are {}", names.join(", "));
            return Err(Problem::new(-32602, text));
        };
        let (text, refused) = match (tool.call)(&params["arguments"]) {
            Ok(text) => (text, false),
            Err(text) => (text, true),
        };
        Ok(json!({"content": [{"type": "text", "text": text}], "isError": refused}))
    }
}
