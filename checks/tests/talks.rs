use std::fs;
use std::path::Path;

const A: &str = "made-up0-0000-0000-0000-000000000001";
const B: &str = "made-up0-0000-0000-0000-000000000002";
const REAL: &str = "0f6f107f-c720-4c9a-8e12-7d4b1f9a2c08"; // the example in Google's documents

fn check(name: &str, ids: &[&str]) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("talks-{name}"));
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("ids.txt"), ids.join("\n") + "\n").expect("ids");
    checks::run(&root, &["talks", "ids.txt"])
}

#[test]
fn one_conversation_and_a_new_one_pass() {
    let made_up = "ok 4 starts, 2 conversations (made up, not from a session)";
    assert_eq!(check("four", &[A, A, B, A]), Ok(made_up.to_string()));
    let three = "ok 3 starts, 2 conversations";
    assert_eq!(check("three", &[REAL, REAL, B]), Ok(three.to_string()));
}

#[test]
fn every_wrong_id_is_red() {
    for (ids, reason) in [
        (&[A, B, B, A][..], "the continued conversation is not"),
        (&[A, A, A, A], "the new conversation is"),
        (&[A, A, B, B], "the resumed conversation is not"),
        (&[A, A, "", A], "line 3: not an id"),
        (&["id", A, B], "line 1: not an id"),
        (&[A, A], "2 ids"),
        (&[A, A, B, A, A], "5 ids"),
    ] {
        let red = check("wrong", ids).expect_err(reason);
        assert!(red.starts_with(reason), "{red}");
    }
    assert!(checks::run(Path::new("."), &["talks", "lost.txt"]).is_err());
}
