//! What a line must be to count as a request, and what each other line is told.

use serde_json::{Value, json};
use workout_mcp::message::{Problem, Request, reply};

/// The whole answer to a line that is no good request.
fn error(line: &str) -> Value {
    let (id, problem) = Request::read(line).err().expect("red");
    serde_json::from_str(&problem.reply(id.as_ref())).expect("JSON")
}

#[test]
fn a_request_has_an_id_and_a_notification_has_none() {
    for id in ["1", "\"one\""] {
        let line = format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/list","params":{{}}}}"#);
        let request = Request::read(&line).ok().expect("a request");
        assert_eq!(request.id.map(|id| id.to_string()).as_deref(), Some(id));
        assert_eq!(request.method, "tools/list");
        assert_eq!(request.params, json!({}));
    }
    for params in ["", r#","params":[]"#] {
        let note = format!(r#"{{"jsonrpc":"2.0","method":"notifications/initialized"{params}}}"#);
        assert!(Request::read(&note).is_ok_and(|n| n.id.is_none()));
    }
}

/// Both versions of the protocol write `id?: string | number` for an error. An id that can be read is
/// given back, and one that cannot is left out: it is never null.
#[test]
fn every_other_line_is_told_what_to_send() {
    let (all, id) = ("jsonrpc, id, method and params", "id must be");
    for (line, code, of, says) in [
        ("hello", -32700, None, "one message on one line"),
        ("[]", -32600, None, all),
        (r#"{"id":1,"method":"m"}"#, -32600, Some(1), all),
        (r#"{"jsonrpc":"1.0","method":"m"}"#, -32600, None, all),
        (r#"{"jsonrpc":"2.0","id":2}"#, -32600, Some(2), all),
        (
            r#"{"jsonrpc":"2.0","id":null,"method":"m"}"#,
            -32600,
            None,
            id,
        ),
        (
            r#"{"jsonrpc":"2.0","id":1.5,"method":"m"}"#,
            -32600,
            None,
            id,
        ),
        (
            r#"{"jsonrpc":"2.0","id":3,"method":"m","params":[]}"#,
            -32602,
            Some(3),
            "params must be",
        ),
    ] {
        let found = error(line);
        assert_eq!(found["error"]["code"], code, "{line}");
        assert_eq!(found.get("id"), of.map(|id| json!(id)).as_ref(), "{line}");
        let text = found["error"]["message"].as_str().expect("text");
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
    let line = format!(r#"{{"jsonrpc":"2.0","id":7,"method":"m","params":{{{params}}}}}"#);
    let request = Request::read(&line).ok().expect("a request");
    let answer = request.fits_version().err();
    let answer = answer.map(|p| p.reply(request.id.as_ref()));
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
