//! A small server for the Model Context Protocol: one JSON message per line, in and out.
//!
//! It speaks version 2026-07-28, where each request names its version. A client that begins with
//! `initialize`, as was done before, gets 2025-11-25, and answers without the fields of the later
//! version. It offers tools and nothing else.

pub mod message;
mod tool;
pub mod units;

use message::{Outcome, Problem, Request};
use serde_json::{Value, json};
use std::io::{self, BufRead, ErrorKind, Read, Write};
pub use tool::{Tool, one};

pub const VERSION: &str = "2026-07-28";
pub const VERSION_BEFORE: &str = "2025-11-25";

/// The most bytes that a line may have. A longer one is not kept in memory.
pub const MAX_LINE: usize = 1024 * 1024;

/// The next line, or what is wrong with it. Nothing when the input ends.
fn next(input: &mut impl BufRead) -> io::Result<Option<Result<String, Problem>>> {
    let mut line = Vec::new();
    let most = MAX_LINE as u64 + 1;
    input.by_ref().take(most).read_until(b'\n', &mut line)?;
    if line.is_empty() {
        return Ok(None);
    }
    if line.len() > MAX_LINE && !line.ends_with(b"\n") {
        input.skip_until(b'\n')?;
        let text = format!("the line is too long: send at most {MAX_LINE} bytes");
        return Ok(Some(Err(Problem::new(-32600, text))));
    }
    let line = String::from_utf8(line).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
    Ok(Some(Ok(line)))
}

/// How far a client is that begins with `initialize`.
#[derive(PartialEq, Eq)]
enum Before {
    No,
    Offered,
    Taken,
}

pub struct Server {
    name: &'static str,
    version: &'static str,
    tools: Vec<Tool>,
    before: Before,
}

impl Server {
    #[must_use]
    pub fn new(name: &'static str, version: &'static str, tools: Vec<Tool>) -> Self {
        Self {
            name,
            version,
            tools,
            before: Before::No,
        }
    }

    /// Answer each line until the input ends.
    ///
    /// # Errors
    /// The input cannot be read, or the output cannot be written.
    pub fn serve(&mut self, mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
        while let Some(line) = next(&mut input)? {
            let answer = match line {
                Ok(line) => self.answer(&line),
                Err(problem) => Some(problem.reply(None)),
            };
            if let Some(answer) = answer {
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
        let Some(id) = &request.id else {
            self.hear(&request.method);
            return None;
        };
        Some(match self.handle(&request) {
            Ok(result) => message::reply(id, &result),
            Err(problem) => problem.reply(Some(id)),
        })
    }

    /// The client takes the version that it was offered: from here on its requests need name none.
    fn hear(&mut self, notification: &str) {
        if self.before == Before::Offered && notification == "notifications/initialized" {
            self.before = Before::Taken;
        }
    }

    /// A request that names a version is held to it, also after `initialize`.
    fn handle(&mut self, request: &Request) -> Outcome {
        if request.method == "initialize" {
            return self.offer(request);
        }
        if request.names_version() || self.before == Before::No {
            return self.now(request);
        }
        if request.method == "ping" {
            return Ok(json!({}));
        }
        if self.before == Before::Offered {
            let text = "the handshake is not done: send notifications/initialized first";
            return Err(Problem::new(-32600, text));
        }
        self.run(request, "ping, tools/list or tools/call")
    }

    /// Answer `initialize` with the one version that has it, whichever the client asked for: it
    /// takes that one, or it leaves.
    fn offer(&mut self, request: &Request) -> Outcome {
        request.opens()?;
        self.before = Before::Offered;
        Ok(
            json!({"protocolVersion": VERSION_BEFORE, "capabilities": {"tools": {}},
            "serverInfo": self.info()}),
        )
    }

    /// A result of 2026-07-28 says that it is whole, which server it is from, and, if it is about
    /// the server itself, how long it may be kept.
    fn now(&self, request: &Request) -> Outcome {
        request.fits_version()?;
        let mut result = match request.method.as_str() {
            "server/discover" => {
                json!({"supportedVersions": [VERSION], "capabilities": {"tools": {}}})
            }
            _ => self.run(request, "server/discover, tools/list or tools/call")?,
        };
        if request.method != "tools/call" {
            result["ttlMs"] = json!(0);
            result["cacheScope"] = json!("private");
        }
        result["resultType"] = json!("complete");
        result["_meta"] = json!({"io.modelcontextprotocol/serverInfo": self.info()});
        Ok(result)
    }

    /// What both versions have. `methods` are those that this client can send.
    fn run(&self, request: &Request, methods: &str) -> Outcome {
        match request.method.as_str() {
            "tools/list" => Ok(self.list()),
            "tools/call" => self.call(&request.params),
            other => Err(Problem::new(
                -32601,
                format!("no method {other}: send {methods}"),
            )),
        }
    }

    fn info(&self) -> Value {
        json!({"name": self.name, "version": self.version})
    }

    fn list(&self) -> Value {
        let tools: Vec<Value> = self.tools.iter().map(Tool::describe).collect();
        json!({"tools": tools})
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
