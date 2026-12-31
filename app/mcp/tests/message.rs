//! What a line must be to count as a request, and what each other line is told.

use serde_json::{Value, json};
use workout_mcp::message::{Problem, Request, reply};

/// The code and the text of the error for a line.
fn error(line: &str) -> (i64, String) {
    let problem = Request::read(line).err().expect("red");
    let answer: Value = serde_json::from_str(&problem.reply(None)).expect("JSON");
    assert_eq!(answer.get("id"), None);
    let error = &answer["error"];
    let text = error["message"].as_str().expect("text");
    (error["code"].as_i64().expect("code"), text.to_string())
}

#[test]
fn a_request_has_an_id_and_a_notification_has_none() {
    for id in ["1", "\"one\""] {
        let line = format!(r#"{{"id":{id},"method":"tools/list","params":{{}}}}"#);
        let request = Request::read(&line).ok().flatten().expect("a request");
        assert_eq!(request.id.to_string(), id);
        assert_eq!(request.method, "tools/list");
        assert_eq!(request.params, json!({}));
    }
    let note = Request::read(r#"{"method":"notifications/initialized"}"#);
    assert!(note.is_ok_and(|n| n.is_none()));
}

#[test]
fn every_other_line_is_told_what_to_send() {
    for (line, code, says) in [
        ("hello", -32700, "one message on one line"),
        ("[]", -32600, "jsonrpc, id, method and params"),
        (r#"{"id":1}"#, -32600, "jsonrpc, id, method and params"),
        (r#"{"id":null,"method":"m"}"#, -32600, "id must be"),
        (r#"{"id":1.5,"method":"m"}"#, -32600, "id must be"),
    ] {
        let (found, text) = error(line);
        assert_eq!(found, code, "{line}");
        assert!(text.contains(says), "{line}: {text}");
    }
}

#[test]
fn an_answer_is_one_line() {
    let line = reply(&json!(1), &json!({"text": "two\nlines"}));
    assert_eq!(
        line,
        r#"{"id":1,"jsonrpc":"2.0","result":{"text":"two\nlines"}}"#
    );
    let mut problem = Problem::new(-32603, "two\nlines");
    problem.data = Some(json!({"more": 1}));
    assert_eq!(
        problem.reply(Some(&json!("a"))),
        r#"{"error":{"code":-32603,"data":{"more":1},"message":"two\nlines"},"id":"a","jsonrpc":"2.0"}"#
    );
}

const META: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;

/// The answer to a request with these parameters, if its version does not fit.
fn unfit(params: &str) -> Value {
    let line = format!(r#"{{"id":7,"method":"m","params":{{{params}}}}}"#);
    let request = Request::read(&line).ok().flatten().expect("a request");
    let answer = request.fits_version().err();
    let answer = answer.map(|p| p.reply(Some(&request.id)));
    serde_json::from_str(&answer.unwrap_or("null".to_string())).expect("JSON")
}

#[test]
fn another_version_is_told_which_one_is_spoken() {
    assert_eq!(unfit(META), json!(null));
    assert_eq!(
        unfit(&META.replace("2026-07", "2031-01")),
        json!({"jsonrpc": "2.0", "id": 7, "error": {"code": -32022, "message": "Unsupported protocol version",
            "data": {"supported": ["2026-07-28"], "requested": "2031-01-28"}}})
    );
    for (params, says) in [
        ("", "protocolVersion \"2026-07-28\" in params._meta"),
        (
            &META.replace("Capabilities", ""),
            "clientCapabilities in params._meta; {}",
        ),
    ] {
        let error = &unfit(params)["error"];
        assert_eq!(error["code"], -32602);
        assert!(
            error["message"].as_str().is_some_and(|t| t.contains(says)),
            "{error}"
        );
    }
}
