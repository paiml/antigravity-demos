//! The ready server as an agent starts it: a program that reads lines and writes lines.

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

/// Start `units`, send one call with these arguments, and take the text of its answer.
fn call(arguments: &Value) -> (Value, Value) {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
        "name": "to_kilos", "arguments": arguments,
        "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {}}}});
    let mut units = Command::new(env!("CARGO_BIN_EXE_units"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("starts");
    let mut input = units.stdin.take().expect("input");
    writeln!(input, "{line}").expect("sent");
    drop(input);
    let out = units.wait_with_output().expect("ends with its input");
    assert!(out.status.success());
    let answer: Value = serde_json::from_slice(&out.stdout).expect("one line of JSON");
    let result = &answer["result"];
    (
        result["isError"].clone(),
        result["content"][0]["text"].clone(),
    )
}

#[test]
fn pounds_become_kilograms() {
    let right = json!("225 lb are 102.06 kg");
    assert_eq!(call(&json!({"pounds": "225"})), (json!(false), right));
    let says = json!("bad weight: heavy: send a number above 0 and below 1000");
    assert_eq!(call(&json!({"pounds": "heavy"})), (json!(true), says));
    let says = json!("pounds must be one text: send exactly {\"pounds\":\"225\"}");
    assert_eq!(call(&json!({"pounds": 225})), (json!(true), says));
}
