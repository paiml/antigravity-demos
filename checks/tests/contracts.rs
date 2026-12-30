use checks::contracts::check;
use checks::shell::Ran;
use std::fs;
use std::path::{Path, PathBuf};

const GOOD: &str = "falsification_tests:\n- id: A\n  test: cargo test -p x --test y z -- --exact\n";

/// A repository with one contract. Each test gives its own name, so none shares a folder.
fn repo(name: &str, yaml: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(root.join("contracts")).expect("folder");
    fs::write(root.join("contracts/a-v1.yaml"), yaml).expect("contract");
    root
}

/// A runner that answers `pv` and `cargo` with what the test wants.
fn answers(pv: i32, cargo: i32, text: &str) -> impl Fn(&Path, &str) -> Result<Ran, String> {
    move |_, line| {
        let code = if line.starts_with("pv ") { pv } else { cargo };
        let text = text.to_string();
        Ok(Ran { code, text })
    }
}

#[test]
fn a_contract_with_a_green_test_passes() {
    let run = answers(0, 0, "test result: ok. 1 passed");
    let text = check(&repo("green", GOOD), &run);
    assert_eq!(text, Ok("ok 1 contracts, 1 tests".to_string()));
}

#[test]
fn a_test_that_does_not_exist_is_red() {
    let run = answers(0, 0, "test result: ok. 0 passed");
    assert!(check(&repo("missing", GOOD), &run).is_err());
}

#[test]
fn every_other_fault_is_red() {
    let ok = "test result: ok. 1 passed";
    let red = |name: &str, yaml: &str, pv, cargo| {
        check(&repo(name, yaml), &answers(pv, cargo, ok)).expect_err(name)
    };
    assert!(red("invalid", GOOD, 1, 0).contains("not valid"));
    assert!(red("failed", GOOD, 0, 101).contains("cargo test"));
    assert!(red("untested", "equations:\n", 0, 0).contains("names no test"));
    assert!(red("loose", "test: cargo test\n", 0, 0).contains("not one exact"));
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("empty");
    fs::create_dir_all(empty.join("contracts")).expect("folder");
    let run = answers(0, 0, ok);
    let nothing = fs::remove_dir(empty.join("contracts/folder-v1.yaml"));
    drop(nothing);
    assert!(check(&empty, &run).is_err_and(|e| e.contains("no contract")));
    assert!(check(&empty.join("nowhere"), &run).is_err());
    fs::create_dir_all(empty.join("contracts/folder-v1.yaml")).expect("folder");
    assert!(check(&empty, &run).is_err_and(|e| e.starts_with("folder-v1.yaml: ")));
}
