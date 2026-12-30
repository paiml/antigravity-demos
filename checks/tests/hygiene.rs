use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A repository of its own with one staged file.
fn repo(name: &str, file: &str, text: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("hygiene-{name}"));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join(file), text).expect("file");
    for args in [["init", "-q"], ["add", "-A"]] {
        let done = Command::new("git").args(args).current_dir(&root).status();
        assert!(done.expect("git").success());
    }
    root
}

fn check(root: &Path) -> Result<String, String> {
    checks::run(root, &["hygiene"])
}

#[test]
fn ordinary_text_passes() {
    let text = "task-list-of-the-whole-long-week, uses: a/b@v4, a@b, risk-free, @name, x@1.\nrust@sha256:00 \u{e9}@\n";
    assert_eq!(
        check(&repo("clean", "a", text)),
        Ok("ok 1 files".to_string())
    );
}

#[test]
fn each_private_text_is_red_and_not_printed() {
    let long = "a1B2".repeat(10);
    for (a, b) in [
        ("AI", "za"),
        ("s", "k-"),
        ("gh", "p_"),
        ("gh", "s_"),
        ("gh", "o_"),
        ("gh", "u_"),
        ("gh", "r_"),
        ("AS", "IA"),
        ("github", "_pat_"),
        ("AK", "IA"),
        ("-----BEG", "IN "),
        ("/ho", "me/"),
        ("/Use", "rs/"),
        ("/mn", "t/"),
        ("MY_gh", "p_"),
        ("KEY_s", "k-"),
        ("a/ho", "me/"),
        ("-----", "-BEG\u{49}N "),
        ("someone", "@example.org "),
    ] {
        let text = format!("first\nx = \"{a}{b}{long}\"\n");
        let fault = check(&repo("red", "a", &text)).expect_err(a);
        assert!(
            fault.starts_with("a:2: ") && !fault.contains(&long),
            "{fault}"
        );
    }
}

#[test]
fn a_name_and_a_staged_text_are_looked_at_too() {
    let name = format!("someone{}", "@example.org");
    let fault = check(&repo("name", &name, "")).expect_err("name");
    assert_eq!(fault, "the name of a file: a mail address");
    let root = repo("staged", "a", &format!("/ho{}", "me/b"));
    fs::write(root.join("a"), "clean").expect("file");
    assert!(check(&root).is_err_and(|e| e.starts_with("a:1: ")));
}

#[test]
fn a_link_is_red() {
    let root = repo("link", "a", "x\\n");
    std::os::unix::fs::symlink("a", root.join("b")).expect("link");
    let done = Command::new("git")
        .args(["add", "b"])
        .current_dir(&root)
        .status();
    assert!(done.expect("git").success());
    assert_eq!(check(&root), Err("b: a link".to_string()));
}

#[test]
fn no_file_is_red() {
    let root = repo("none", "a", "x\n");
    fs::remove_dir_all(root.join(".git/objects")).expect("removed");
    fs::create_dir(root.join(".git/objects")).expect("folder");
    assert!(check(&root).is_err_and(|e| e.starts_with("a: ")));
    fs::remove_file(root.join(".git/index")).expect("removed");
    assert!(check(&root).is_err_and(|e| e.starts_with("no file")));
}
