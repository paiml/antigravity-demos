//! What the server answers, from the first line to the end of the input.

use serde_json::{Value, json};
use workout_mcp::{Server, Tool, one};

fn echo() -> Server {
    let tool = Tool {
        name: "echo",
        description: "Say it again.",
        input: ("text", json!({"type": "string"})),
        deletes: false,
        call: Box::new(|sent| one(sent, "text", "hello").map(str::to_string)),
    };
    Server::new("test", "1.0", vec![tool])
}

/// The answer to a request that names its version, as 2026-07-28 wants it.
fn ask(method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {}});
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let answer = echo().answer(&line.to_string()).expect("an answer");
    serde_json::from_str(&answer).expect("JSON")
}

#[test]
fn it_says_what_it_is_and_what_it_offers() {
    let found = &ask("server/discover", json!({}))["result"];
    assert_eq!(found["supportedVersions"], json!(["2026-07-28"]));
    assert_eq!(found["resultType"], "complete");
    let from = &found["_meta"]["io.modelcontextprotocol/serverInfo"];
    assert_eq!(*from, json!({"name": "test", "version": "1.0"}));
    let list = &ask("tools/list", json!({}))["result"];
    assert_eq!(list["tools"], json!([echo().tools[0].describe()]));
}

#[test]
fn a_tool_answers_and_refuses_in_the_result() {
    let call = |sent: Value| ask("tools/call", json!({"name": "echo", "arguments": sent}));
    let good = &call(json!({"text": "hi"}))["result"];
    assert_eq!(good["content"], json!([{"type": "text", "text": "hi"}]));
    assert_eq!(good["isError"], false);
    let bad = &call(json!({}))["result"];
    assert_eq!(bad["isError"], true);
    let error = &ask("tools/call", json!({"name": "eco"}))["error"];
    assert_eq!(
        *error,
        json!({"code": -32602, "message": "no tool \"eco\": the tools are echo"})
    );
    let error = &ask("resources/list", json!({}))["error"];
    assert_eq!(error["code"], -32601);
    assert_eq!(ask("ping", json!({}))["error"]["code"], -32601);
}

/// All that the server prints for these lines.
fn serve(lines: &str) -> Vec<Value> {
    let mut out = Vec::new();
    echo().serve(lines.as_bytes(), &mut out).expect("served");
    let text = String::from_utf8(out).expect("text");
    let read = |line| serde_json::from_str(line).expect("JSON");
    text.lines().map(read).collect()
}

#[test]
fn a_client_that_shakes_hands_gets_the_version_before() {
    let answers = serve(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}
{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":3,"method":"ping"}
{"jsonrpc":"2.0","id":4,"method":"tools/list"}
no JSON
"#,
    );
    let ids: Vec<&Value> = answers.iter().map(|a| &a["id"]).collect();
    assert_eq!(
        ids,
        [&json!(1), &json!(2), &json!(3), &json!(4), &json!(null)]
    );
    assert_eq!(answers[0]["error"]["code"], -32602);
    assert_eq!(answers[1]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(answers[2]["result"]["resultType"], "complete");
    assert_eq!(answers[3]["result"]["tools"][0]["name"], "echo");
    assert_eq!(answers[4]["error"]["code"], -32700);
}
