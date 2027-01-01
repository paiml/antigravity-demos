use checks::receipts::write;
use checks::shell::{Ran, alone};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const FLOW: &str = "owner/repo/.github/workflows/ci.yml@refs/heads/main";
const OUT: &str = "demos/part/01/commands.out";
const OTHER: &str = "demos/part/02/commands.out";

fn git(root: &Path, args: &[&str]) -> String {
    let who = ["git", "-c", "user.name=a", "-c", "user.email=a"];
    let ran = alone(root, &[&who, args].concat()).expect("git");
    assert_eq!(ran.code, 0, "{}", ran.text);
    ran.text
}

/// A repository of its own with one commit and two demos.
fn repo(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("receipts-{name}"));
    let _ = fs::remove_dir_all(&root);
    for number in ["01", "02"] {
        let demo = root.join("demos/part").join(number);
        fs::create_dir_all(&demo).expect("folder");
        fs::write(demo.join("commands.out"), "hello\n").expect("out");
    }
    fs::write(root.join(".gitignore"), "/receipts\ntarget/\n").expect("ignore");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "one"]);
    root
}

/// Everything runs, but for `make`: there `make` stands in, and sees the folder it is called in.
fn with(root: &Path, make: &dyn Fn(&Path, &str) -> i32) -> Result<String, String> {
    write(root, FLOW, &|dir, words| match words {
        ["make", target] => Ok(Ran {
            code: make(dir, target),
            text: format!("{target} said this"),
        }),
        _ => alone(dir, words),
    })
}

/// The reason, and no receipt is left.
fn red(root: &Path, make: &dyn Fn(&Path, &str) -> i32) -> String {
    let reason = with(root, make).expect_err("red");
    assert!(!root.join("receipts/part-01.source-receipt.json").exists());
    reason
}

#[test]
fn every_demo_of_a_clean_commit_gets_a_receipt() {
    let root = repo("green");
    let ids = git(&root, &["rev-parse", "HEAD", "HEAD^{tree}"]);
    let ids: Vec<&str> = ids.lines().collect();
    assert_eq!(
        with(&root, &|_, _| 0),
        Ok(format!("ok 2 receipts for {}", ids[0]))
    );
    for demo in ["part-01", "part-02"] {
        let path = root.join(format!("receipts/{demo}.source-receipt.json"));
        let text = fs::read_to_string(path).expect("receipt");
        let got: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        let want = serde_json::json!({
            "schema_version": 1, "repo": "antigravity-demos", "demo": demo,
            "commit": ids[0], "tree_sha": ids[1], "workflow_ref": FLOW,
            "pmat_comply": "pass", "coverage_pct": 100.0, "pv_contracts": "pass",
            // printf 'hello\n' | sha256sum
            "commands_out_sha256": "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03",
        });
        assert_eq!(got, want);
    }
}

#[test]
fn a_check_that_is_red_gives_no_receipt() {
    for bad in ["comply", "contracts", "coverage", "demos"] {
        let root = repo(bad);
        let reason = red(&root, &|_, target| i32::from(target == bad));
        assert_eq!(reason, format!("make {bad}\n{bad} said this"));
    }
}

#[test]
fn what_is_not_in_the_commit_reaches_no_check() {
    let root = repo("beside");
    let first = git(&root, &["rev-parse", "HEAD"]);
    fs::write(root.join(OUT), "other\n").expect("out");
    git(&root, &["commit", "-qam", "two"]);
    let second = git(&root, &["rev-parse", "HEAD"]);
    // Git is told to show the first commit in place of the second, and nothing of two changes.
    git(&root, &["replace", second.trim(), first.trim()]);
    git(&root, &["update-index", "--assume-unchanged", OUT]);
    git(&root, &["update-index", "--skip-worktree", OTHER]);
    fs::write(root.join(OUT), "hello\n").expect("out");
    fs::remove_file(root.join(OTHER)).expect("other");
    for hidden in [
        "new",
        "receipts.toml",
        "target/check",
        "demos/part/01/target/x",
    ] {
        let file = root.join(hidden);
        fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        fs::write(file, "").expect("hidden");
    }
    let seen = |copy: &Path, _: &str| {
        let is =
            |file: &str, want: &str| fs::read_to_string(copy.join(file)).is_ok_and(|t| t == want);
        let status = git(copy, &["status", "--porcelain", "--ignored"]);
        i32::from(!(status.is_empty() && is(OUT, "other\n") && is(OTHER, "hello\n")))
    };
    assert_eq!(
        with(&root, &seen),
        Ok(format!("ok 2 receipts for {}", second.trim()))
    );
}

#[test]
fn a_commit_on_no_branch_without_its_history_gets_its_own_receipt() {
    let root = repo("detached");
    git(&root, &["checkout", "-q", "--detach"]);
    fs::write(root.join(OUT), "other\n").expect("out");
    git(&root, &["commit", "-qam", "two"]);
    let id = git(&root, &["rev-parse", "HEAD"]);
    fs::write(root.join(".git/shallow"), &id).expect("shallow");
    assert_eq!(git(&root, &["rev-list", "--count", "HEAD"]), "1\n");
    let seen = |copy: &Path, _: &str| {
        i32::from(!fs::read_to_string(copy.join(OUT)).is_ok_and(|text| text == "other\n"))
    };
    assert_eq!(
        with(&root, &seen),
        Ok(format!("ok 2 receipts for {}", id.trim()))
    );
    for (demo, sum) in [
        // printf 'other\n' | sha256sum
        (
            "part-01",
            "7e4fa2eb8c7ac089739d5defc4489fad68a100d92082ca35c6b40a4524821f87",
        ),
        (
            "part-02",
            "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03",
        ),
    ] {
        let path = root.join(format!("receipts/{demo}.source-receipt.json"));
        let text = fs::read_to_string(path).expect("receipt");
        let got: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(got["commit"], id.trim());
        assert_eq!(got["commands_out_sha256"], sum);
    }
}

#[test]
fn a_commit_that_is_changed_or_not_whole_gives_no_receipt() {
    let root = repo("writes"); // a check that leaves a file
    let leave = |copy: &Path, _: &str| i32::from(fs::write(copy.join("new"), "").is_err());
    assert!(red(&root, &leave).contains("?? new"));

    let root = repo("moved"); // a check that commits
    let commit = |copy: &Path, _: &str| {
        git(copy, &["commit", "-q", "--allow-empty", "-m", "x"]);
        0
    };
    assert_eq!(red(&root, &commit), "the checks changed the commit:\n");

    let root = repo("missing"); // a demo whose output is not in the commit
    git(&root, &["rm", "-q", OUT]);
    fs::create_dir_all(root.join("demos/part/01")).expect("folder");
    fs::write(root.join("demos/part/01/README.md"), "").expect("readme");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    assert!(red(&root, &|_, _| 0).contains(OUT));

    let root = repo("ends"); // git calls a file with other line ends unchanged
    fs::write(root.join(".gitattributes"), "*.out text eol=crlf\n").expect("attributes");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    let reason = red(&root, &|_, _| 0);
    assert_eq!(reason, format!("{OUT}: not the file of the commit"));
}

#[test]
fn a_folder_that_is_there_or_a_wrong_workflow_gives_no_receipt() {
    let root = repo("there");
    fs::create_dir(root.join("receipts")).expect("folder");
    assert_eq!(red(&root, &|_, _| 0), "receipts: there already");
    for flow in [
        "",
        "a/b/c",
        "a/b@c",
        "/b/c@d",
        "a/b/c@",
        "a/b/c@d e",
        "a/b/c@\"d",
    ] {
        let reason = checks::run(&root, &["receipts", flow]).expect_err(flow);
        assert_eq!(reason, format!("not a workflow: {flow:?}"));
    }
}

#[test]
fn a_receipt_that_cannot_be_written_takes_the_others_with_it() {
    let root = repo("long"); // the name of the last receipt is longer than a file name may be
    let demo = root
        .join("demos")
        .join("z".repeat(150))
        .join("1".repeat(150));
    fs::create_dir_all(&demo).expect("folder");
    fs::write(demo.join("commands.out"), "hello\n").expect("out");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    assert!(red(&root, &|_, _| 0).starts_with("receipts: "));
    assert!(!root.join("receipts").exists());
}

#[test]
fn a_caller_cannot_tell_make_to_go_on_after_a_fault() {
    let root = repo("caller");
    let makefile = "comply contracts coverage demos:\n\tfalse\n";
    fs::write(root.join("Makefile"), makefile).expect("makefile");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    let ran = Command::new(env!("CARGO_BIN_EXE_check"))
        .args(["receipts", FLOW])
        .current_dir(&root)
        .env("MAKEFLAGS", "-i")
        .output()
        .expect("check");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(said.starts_with("RED make comply\n"), "{said}");
    assert!(!root.join("receipts").exists());
}

#[test]
fn a_folder_that_comes_while_the_checks_run_is_left_alone() {
    let root = repo("race");
    let other = root.join("receipts/other");
    let make = |_: &Path, _: &str| i32::from(fs::create_dir_all(&other).is_err());
    assert!(red(&root, &make).starts_with("receipts: "));
    assert!(other.exists());
}
