//! Answers that fit are green in any order. Each planted fault is red and is named.

use std::fs;
use std::path::Path;

const WANT: &str = r#"{"id":1,"result":{"_meta":{"io.modelcontextprotocol/serverInfo":{"name":"a","version":"1"}},"tools":[]}}
{"id":2,"result":{"content":[{"text":"purged 2"}]}}
{"error":{"code":-32700}}
"#;

fn check(want: &str, got: &str) -> Result<String, String> {
    let name = std::thread::current().name().expect("test").to_string();
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("answers")
        .join(name);
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("want"), want).expect("want");
    fs::write(root.join("got"), got).expect("got");
    checks::run(&root, &["answers", "want", "got"])
}

#[test]
fn the_order_and_the_version_are_free() {
    let mut lines: Vec<&str> = WANT.lines().collect();
    lines.reverse();
    let got = lines
        .join("\n")
        .replace("\"version\":\"1\"", "\"version\":\"2\"");
    assert_eq!(check(WANT, &got), Ok("ok 3 answers".to_string()));
}

#[test]
fn every_wrong_answer_is_named() {
    let second = r#"{"id":2,"result":{"content":[{"text":"purged 2"}]}}"#;
    for (from, to, says) in [
        (
            "purged 2",
            "purged 3",
            "id 2: /result/content[0]/text\n  wanted \"purged 2\"\n  got    \"purged 3\"",
        ),
        (second, "", "line 2: not JSON"),
        (
            second,
            r#"{"id":1}"#,
            "line 2: a second answer with this id",
        ),
        (
            second,
            r#"{"id":3}"#,
            "id 2: /id\n  wanted 2\n  got    nothing",
        ),
        (
            "\"name\":\"a\"",
            "\"name\":\"b\"",
            "/result/_meta/\"io.modelcontextprotocol/serverInfo\"/name\n",
        ),
        (
            "[]",
            "[1]",
            "id 1: /result/tools\n  wanted []\n  got    nothing",
        ),
        ("-32700", "-32600", "id none: /error/code"),
    ] {
        let fault = check(WANT, &WANT.replace(from, to)).expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    assert_eq!(check(WANT, ""), Err("got: no answer".to_string()));
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let fault = checks::run(root, &["answers", "no-such-file", "got"]);
    assert!(fault.is_err_and(|e| e.starts_with("no-such-file: ")));
}

/// A list and an object with the number 0 as a name are two things, and so are a slash in a name
/// and a step.
#[test]
fn two_places_never_look_the_same() {
    for (want, got, says) in [
        (r#"["x"]"#, r#"{"0":"x"}"#, "/result[0]\n"),
        (r#"{"a/b":1}"#, r#"{"a":{"b":1}}"#, "/result/\"a/b\"\n"),
        (r#"{"a[0]":1}"#, r#"{"a":[1]}"#, "/result/\"a[0]\"\n"),
        (r#"{"":{"a":1}}"#, r#"{"/a":1}"#, "/result/\"\"/a\n"),
    ] {
        let line = |part: &str| format!(r#"{{"id":1,"result":{part}}}"#);
        let fault = check(&line(want), &line(got)).expect_err(want);
        assert!(fault.contains(says), "{fault}");
    }
}

#[test]
fn only_the_version_of_the_server_is_free() {
    let before = |info: &str| format!(r#"{{"id":1,"result":{{"serverInfo":{info}}}}}"#);
    let want = before(r#"{"name":"a","version":"1"}"#);
    assert!(check(&want, &want.replace("\"1\"", "\"2\"")).is_ok());
    let none = "got: line 1: a server without a version";
    for info in [r#"{"name":"a"}"#, r#"{"name":"a","version":2}"#, "[]"] {
        assert_eq!(check(&want, &before(info)), Err(none.to_string()));
    }
    let gone = WANT.replace(",\"version\":\"1\"", "");
    assert_eq!(check(WANT, &gone), Err(none.to_string()));
    let tool =
        |n: i32| format!(r#"{{"id":1,"result":{{"x":{{"serverInfo":{{"version":"{n}"}}}}}}}}"#);
    let fault = check(&tool(1), &tool(2)).expect_err("another place");
    assert!(fault.contains("/result/x/serverInfo/version\n"), "{fault}");
}
