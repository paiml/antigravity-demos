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
    let text = "task-list, uses: a/b@v4, a@b, risk-free, @name, x@1.\nrust@sha256:00 \u{e9}@\n";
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
        ("github", "_pat_"),
        ("AK", "IA"),
        ("-----BEG", "IN "),
        ("/ho", "me/"),
        ("/Use", "rs/"),
        ("/mn", "t/"),
        ("someone", "@example.org "),
    ] {
        let text = format!("first\nx = \"{a}{b}{long}\"\n");
        let fault = check(&repo("red", "a", &text)).expect_err(a);
        assert!(
            fault.starts_with("a:2: ") && !fault.contains(&long),
            "{fault}"
        );
    }
    let root = repo("name", &format!("someone{}", "@example.org"), "x\n");
    assert!(check(&root).is_err());
}

#[test]
fn no_file_is_red() {
    let root = repo("none", "a", "");
    fs::remove_file(root.join("a")).expect("removed");
    assert!(check(&root).is_err());
    fs::remove_file(root.join(".git/index")).expect("removed");
    assert!(check(&root).is_err_and(|e| e.starts_with("no file")));
}
