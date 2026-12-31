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
            "id 2: /result/content/0/text\n  wanted \"purged 2\"\n  got    \"purged 3\"",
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
        ("\"name\":\"a\"", "\"name\":\"b\"", "serverInfo/name"),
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
