//! One line in, one line out: requests, results and errors in the form of JSON-RPC 2.0.

use crate::VERSION;
use serde_json::{Value, json};

const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const ABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";

/// Why a request has no result.
pub struct Problem {
    code: i32,
    text: String,
    pub data: Option<Value>,
}

pub type Outcome = Result<Value, Problem>;

pub struct Request {
    pub id: Value,
    pub method: String,
    pub params: Value,
}

pub fn reply(id: &Value, result: &Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string()
}

impl Problem {
    pub fn new(code: i32, text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            code,
            text,
            data: None,
        }
    }

    /// The error as a line. Without an id, when the request had none that can be read.
    pub fn reply(self, id: Option<&Value>) -> String {
        let mut line = json!({"jsonrpc": "2.0",
            "error": {"code": self.code, "message": self.text}});
        if let Some(data) = self.data {
            line["error"]["data"] = data;
        }
        if let Some(id) = id {
            line["id"] = id.clone();
        }
        line.to_string()
    }
}

impl Request {
    /// Read a line. A message without an id is a notification: `None`, it gets no answer.
    pub fn read(line: &str) -> Result<Option<Self>, Problem> {
        let message: Value = serde_json::from_str(line)
            .map_err(|_| Problem::new(-32700, "not JSON: send one message on one line"))?;
        let Some(method) = message["method"].as_str() else {
            let text = "no method: send an object with jsonrpc, id, method and params";
            return Err(Problem::new(-32600, text));
        };
        let Some(id) = message.get("id") else {
            return Ok(None);
        };
        if !(id.is_string() || id.is_i64() || id.is_u64()) {
            return Err(Problem::new(
                -32600,
                "id must be a string or a whole number",
            ));
        }
        Ok(Some(Self {
            id: id.clone(),
            method: method.to_string(),
            params: message["params"].clone(),
        }))
    }

    /// Whether the request names the version that is spoken here, and what the client can do.
    pub fn fits_version(&self) -> Result<(), Problem> {
        let meta = &self.params["_meta"];
        let Some(asked) = meta[VERSION_KEY].as_str() else {
            let text = format!(
                "no version: send {VERSION_KEY} {VERSION:?} in params._meta, or initialize"
            );
            return Err(Problem::new(-32602, text));
        };
        if asked != VERSION {
            return Err(Problem {
                code: -32022,
                text: "Unsupported protocol version".to_string(),
                data: Some(json!({"supported": [VERSION], "requested": asked})),
            });
        }
        if !meta[ABILITIES_KEY].is_object() {
            let text = format!("send {ABILITIES_KEY} in params._meta; {{}} will do");
            return Err(Problem::new(-32602, text));
        }
        Ok(())
    }
}
