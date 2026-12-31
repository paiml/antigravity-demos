use std::fs;
use std::path::Path;

const A: &str = "made-up0-0000-0000-0000-000000000001";
const B: &str = "made-up0-0000-0000-0000-000000000002";
const REAL: &str = "0f6f107f-c720-4c9a-8e12-7d4b1f9a2c08"; // the example in Google's documents
const OTHER: &str = "0f6f107f-c720-4c9a-8e12-7d4b1f9a2c09";

fn check(name: &str, ids: &[&str], starts: &str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("talks-{name}"));
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("ids.txt"), ids.join("\n") + "\n").expect("ids");
    checks::run(&root, &["talks", "ids.txt", starts])
}

#[test]
fn one_conversation_and_a_new_one_pass() {
    let made_up = "ok 4 starts, 2 conversations (made up, not from a session)";
    assert_eq!(check("four", &[A, A, B, A], "4"), Ok(made_up.to_string()));
    let three = "ok 3 starts, 2 conversations";
    let real = check("three", &[REAL, REAL, OTHER], "3");
    assert_eq!(real, Ok(three.to_string()));
    let one_made_up = check("three", &[REAL, REAL, B], "3");
    assert!(one_made_up.is_ok_and(|said| said.contains("made up")));
}

#[test]
fn every_wrong_id_is_red() {
    let long = format!("{A}\r");
    let dashes = "-".repeat(36);
    for (ids, reason) in [
        (&[A, B, B, A][..], "the continued conversation is not"),
        (&[A, A, A, A], "the new conversation is"),
        (&[A, A, B, B], "the resumed conversation is not"),
        (&[A, A, "", A], "line 3: not an id"),
        (&["id", A, B, A], "line 1: not an id"),
        (&[A, &long, B, A], "line 2: not an id"),
        (&[A, A, B, &dashes], "line 4: not an id"),
        (&[A, A, B, A, ""], "line 5: not an id"),
        (&[], "line 1: not an id"),
        (&[A, A], "2 ids, not 4"),
        (&[A, A, B], "3 ids, not 4"),
        (&[A, A, B, A, A], "5 ids, not 4"),
    ] {
        let red = check("wrong", ids, "4").expect_err(reason);
        assert!(red.starts_with(reason), "{red}");
    }
    let red = check("count", &[A, A, B, A], "3").expect_err("four");
    assert_eq!(red, "4 ids, not 3");
    let red = check("count", &[A, A], "2").expect_err("two");
    assert_eq!(red, "2 starts: say 3 or 4");
    assert!(checks::run(Path::new("."), &["talks", "lost.txt", "4"]).is_err());
}
