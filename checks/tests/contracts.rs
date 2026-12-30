use checks::contracts::check;
use checks::shell::Ran;
use std::fs;
use std::path::{Path, PathBuf};

const GOOD: &str = "falsification_tests:\n  - id: A\n    rule: a\n    prediction: b\n    test: cargo test -p x --test y z -- --exact\n    if_fails: c\nqa_gate:\n";
const PASSED: &str = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured";

/// A repository with one contract, in a new folder of its own.
fn repo(name: &str, file: &str, yaml: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("contracts")).expect("folder");
    fs::write(root.join("contracts").join(file), yaml).expect("contract");
    root
}

/// A runner that answers `pv` and `cargo` with what the test wants.
fn answers(pv: i32, cargo: i32, text: &str) -> impl Fn(&Path, &[&str]) -> Result<Ran, String> {
    move |_, words| {
        let code = if words[0] == "pv" { pv } else { cargo };
        let text = text.to_string();
        Ok(Ran { code, text })
    }
}

#[test]
fn a_contract_with_a_green_test_passes() {
    let root = repo("green", "a-v1.yaml", GOOD);
    fs::create_dir(root.join("contracts/.pv")).expect("cache");
    let text = check(&root, &answers(0, 0, PASSED));
    assert_eq!(text, Ok("ok 1 contracts, 1 tests".to_string()));
}

#[test]
fn a_test_that_does_not_exist_is_red() {
    for text in [
        "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured",
        "it said: test result: ok. 1 passed; 0 failed; 0 ignored;",
    ] {
        let run = answers(0, 0, text);
        assert!(check(&repo("missing", "a-v1.yaml", GOOD), &run).is_err());
    }
}

#[test]
fn every_other_fault_is_red() {
    let red = |file: &str, yaml: &str, pv, cargo, says: &str| {
        let fault = check(&repo("red", file, yaml), &answers(pv, cargo, PASSED)).expect_err(says);
        assert!(fault.contains(says), "{fault}");
    };
    red("a-v1.yaml", GOOD, 1, 0, "not valid");
    red("a-v1.yaml", GOOD, 0, 101, "cargo test");
    red("a-v1.yaml", "equations:\n", 0, 0, "not one list");
    for file in [
        "a.yaml",
        "a-v2.yaml",
        "a b-v1.yaml",
        "a;true #-v1.yaml",
        ".pv",
    ] {
        red(file, GOOD, 0, 0, "not a contract");
    }
    let root = repo("folder", "a-v1.yaml", GOOD);
    let run = answers(0, 0, PASSED);
    fs::remove_file(root.join("contracts/a-v1.yaml")).expect("removed");
    assert!(check(&root, &run).is_err_and(|e| e.contains("no contract")));
    assert!(check(&root.join("nowhere"), &run).is_err());
    std::os::unix::fs::symlink(&root, root.join("contracts/.pv")).expect("link");
    assert!(check(&root, &run).is_err_and(|e| e.starts_with(".pv: ")));
    fs::remove_file(root.join("contracts/.pv")).expect("removed");
    fs::create_dir(root.join("contracts/a-v1.yaml")).expect("folder");
    assert!(check(&root, &run).is_err_and(|e| e.starts_with("a-v1.yaml: ")));
}
