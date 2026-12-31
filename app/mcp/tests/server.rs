//! What the server answers, from the first line to the end of the input.

use serde_json::{Value, json};
use workout_mcp::{MAX_LINE, Server, Tool, one};

fn tool() -> Tool {
    Tool {
        name: "echo",
        description: "Say it again.",
        input: ("text", json!({"type": "string"})),
        deletes: false,
        call: Box::new(|sent| one(sent, "text", "hello").map(str::to_string)),
    }
}

fn echo() -> Server {
    Server::new("test", "1.0", vec![tool()])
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
    assert_eq!(list["tools"], json!([tool().describe()]));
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

/// All that a new server prints for these lines.
fn serve(lines: &[&str]) -> Vec<Value> {
    let mut out = Vec::new();
    echo()
        .serve(lines.join("\n").as_bytes(), &mut out)
        .expect("served");
    let text = String::from_utf8(out).expect("text");
    let read = |line| serde_json::from_str(line).expect("JSON");
    text.lines().map(read).collect()
}

const OPEN: &str = concat!(
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","#,
    r#""capabilities":{},"clientInfo":{"name":"c","version":"1"}}}"#
);
const TAKEN: &str = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;

fn request(id: i32, method: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method}).to_string()
}

/// 2025-11-25: a ping "MUST respond promptly with an empty response", and no result has a field that
/// only 2026-07-28 knows. An older version is answered with this one: "the server MUST respond with
/// another protocol version it supports".
#[test]
fn a_client_that_shakes_hands_gets_the_version_before() {
    let (ping, list) = (request(2, "ping"), request(3, "tools/list"));
    let older = OPEN.replace("2025-11-25", "2025-06-18");
    for open in [OPEN, &older] {
        let answers = serve(&[open, &ping, TAKEN, &list]);
        let result: Vec<&Value> = answers.iter().map(|a| &a["result"]).collect();
        let server = json!({"name": "test", "version": "1.0"});
        assert_eq!(
            result,
            [
                &json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {}},
                    "serverInfo": server}),
                &json!({}),
                &json!({"tools": [tool().describe()]}),
            ]
        );
    }
    let answers = serve(&[OPEN, TAKEN, &request(2, "server/discover")]);
    assert_eq!(answers[1]["error"]["code"], -32601);
}

/// The code of the last answer to these lines.
fn code(lines: &[&str]) -> Value {
    serve(lines).pop().expect("an answer")["error"]["code"].clone()
}

#[test]
fn a_handshake_does_not_switch_the_version_check_off() {
    let list = &request(2, "tools/list");
    assert_eq!(code(&["no JSON"]), -32700);
    assert_eq!(code(&["no JSON", list]), -32602);
    assert_eq!(code(&[TAKEN, list]), -32602);
    let unknown = &OPEN.replace("2025-11-25", "2031-01-28");
    assert_eq!(code(&[unknown, list]), -32600);
    for part in "protocolVersion capabilities clientInfo name version".split(' ') {
        let open = &OPEN.replace(&format!("\"{part}\""), "\"other\"");
        assert_eq!(code(&[open]), -32602, "{part}");
        assert_eq!(code(&[open, TAKEN, list]), -32602, "{part}");
    }
    let named = &list.replace(
        '}',
        r#","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2031-01-28"}}}"#,
    );
    assert_eq!(code(&[OPEN, TAKEN, named]), -32022);
}

#[test]
fn a_line_that_is_too_long_is_refused_and_the_next_one_is_read() {
    let line = request(1, "tools/list");
    let longest = line.clone() + &" ".repeat(MAX_LINE - line.len());
    assert_eq!(code(&[&longest]), -32602);
    let answers = serve(&[
        &longest,
        &(longest.clone() + " "),
        &request(2, "tools/list"),
    ]);
    assert_eq!(answers[0]["id"], 1);
    assert_eq!(answers[1]["error"]["code"], -32600);
    assert_eq!(answers[1].get("id"), None);
    assert_eq!(answers[2]["id"], 2);
}
