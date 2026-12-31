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

/// What is wrong with a line, and the id of its request if that can be read.
pub type Unread = (Option<Value>, Problem);

/// A message with a method. Without an id it is a notification, which gets no answer.
pub struct Request {
    pub id: Option<Value>,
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

    /// The error as a line. Without an id, when the request had none that can be read: the protocol
    /// has `id?: string | number` here, so null would be wrong.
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

fn is_id(id: &Value) -> bool {
    id.is_string() || id.is_i64() || id.is_u64()
}

/// The method of a message that has the form of JSON-RPC 2.0.
fn method(message: &Value) -> Result<&str, Problem> {
    let refused = |what: &str| {
        let text = format!("{what}: send an object with jsonrpc, id, method and params");
        Problem::new(-32600, text)
    };
    if message["jsonrpc"] != "2.0" {
        return Err(refused("no \"jsonrpc\":\"2.0\""));
    }
    if message.get("id").is_some_and(|id| !is_id(id)) {
        let text = "id must be a string or a whole number";
        return Err(Problem::new(-32600, text));
    }
    message["method"]
        .as_str()
        .ok_or_else(|| refused("no method"))
}

/// Whether the parameters have names. A request may also have none at all.
fn has_names(message: &Value) -> Result<(), Problem> {
    let named = message.get("params").is_none_or(Value::is_object);
    let not = || Problem::new(-32602, "params must be an object");
    named.then_some(()).ok_or_else(not)
}

impl Request {
    /// Read a line, in the form that both versions of the protocol ask for.
    pub fn read(line: &str) -> Result<Self, Unread> {
        let not_json = |_| Problem::new(-32700, "not JSON: send one message on one line");
        let message: Value = serde_json::from_str(line).map_err(|e| (None, not_json(e)))?;
        let id = message.get("id").filter(|id| is_id(id)).cloned();
        let unread = |problem| (id.clone(), problem);
        let method = method(&message).map_err(unread)?;
        if id.is_some() {
            has_names(&message).map_err(unread)?;
        }
        Ok(Self {
            method: method.to_string(),
            params: message["params"].clone(),
            id,
        })
    }

    /// Whether the request says in which version it is. Only 2026-07-28 and later have this.
    pub fn names_version(&self) -> bool {
        self.params["_meta"].get(VERSION_KEY).is_some()
    }

    /// Whether `initialize` has the parameters that 2025-11-25 asks for.
    pub fn opens(&self) -> Result<(), Problem> {
        let (sent, client) = (&self.params, &self.params["clientInfo"]);
        let texts = [
            &sent["protocolVersion"],
            &client["name"],
            &client["version"],
        ];
        if texts.into_iter().all(Value::is_string) && sent["capabilities"].is_object() {
            return Ok(());
        }
        let text = "send protocolVersion, capabilities, and clientInfo with a name and a version";
        Err(Problem::new(-32602, text))
    }

    /// Whether the request names the version that is spoken here, and what the client can do.
    pub fn fits_version(&self) -> Result<(), Problem> {
        let meta = &self.params["_meta"];
        let Some(asked) = meta[VERSION_KEY].as_str() else {
            let text = format!(
                "no version: send {VERSION_KEY} {VERSION:?} in params._meta, or begin with initialize"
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
