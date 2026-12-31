//! What the server must offer, and what it must say.
//!
//! The tool is `plates_per_side`. It takes one text, `kilos`: the weight of the bar with its
//! plates. The bar has 20 kg. The plates are 25, 20, 15, 10, 5, 2.5 and 1.25 kg, the heavy ones
//! first, each as often as it is needed.

use serde_json::{Value, json};

/// The result of one request, asked in the version of the protocol that the server speaks.
fn ask(method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {}});
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let answer = plates::server().answer(&line.to_string());
    let answer: Value = serde_json::from_str(&answer.expect("an answer")).expect("JSON");
    answer["result"].clone()
}

/// Whether the call was refused, and the text of the answer.
fn call(kilos: &str) -> (Value, Value) {
    let params = json!({"name": "plates_per_side", "arguments": {"kilos": kilos}});
    let result = ask("tools/call", params);
    (
        result["isError"].clone(),
        result["content"][0]["text"].clone(),
    )
}

#[test]
fn the_tool_is_in_the_list() {
    let tools = ask("tools/list", json!({}))["tools"].clone();
    assert_eq!(tools[0]["name"], "plates_per_side");
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["kilos"]));
    assert_eq!(tools[0]["annotations"]["readOnlyHint"], true);
}

#[test]
fn it_says_which_plates_go_on_each_side() {
    assert_eq!(call("100"), (json!(false), json!("25 + 15")));
    assert_eq!(call("142.5"), (json!(false), json!("25 + 25 + 10 + 1.25")));
    assert_eq!(call("20"), (json!(false), json!("the bar alone")));
}

#[test]
fn a_wrong_weight_is_told_what_to_send() {
    let says = "send a weight from 20 to 500 in steps of 2.5, such as 100";
    for wrong in ["15", "101", "heavy", "502.5"] {
        assert_eq!(call(wrong), (json!(true), json!(says)), "{wrong}");
    }
}
