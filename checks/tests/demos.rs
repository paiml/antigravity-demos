use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const STEP: &str = "cat note; printf $CHECK; exit 3";
const OUT: &str = "$ cat note; printf $CHECK; exit 3\nhello\nhi\n[exit 3]\n";

/// A repository of its own with one demo in it, all of it staged.
fn repo(name: &str, step: &str, out: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("demos-{name}"));
    let _ = fs::remove_dir_all(&root);
    let demo = root.join("demos/part/01");
    fs::create_dir_all(&demo).expect("folder");
    let steps = format!(
        "schema_version = 1\ndemo = \"part-01\"\ntier = \"local\"\n[environment]\nnetwork = \"none\"\n\
         workdir = \".\"\ncols = 100\nrows = 30\nenv = {{ CHECK = \"hi\" }}\n[[step]]\nid = \"a\"\n\
         kind = \"run\"\ntype = \"{step}\"\nexit = 3\ntimeout_s = 1\n"
    );
    fs::write(demo.join("steps.toml"), steps).expect("steps");
    fs::write(demo.join("commands.out"), out).expect("out");
    fs::write(root.join("note"), "hello\n").expect("note");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    root
}

fn check(root: &Path) -> Result<String, String> {
    checks::run(root, &["demos"])
}

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git").args(args).current_dir(root).status();
    assert!(done.expect("git").success());
}

#[test]
fn a_demo_that_prints_its_commands_out_passes() {
    let root = repo("green", STEP, OUT);
    assert_eq!(check(&root), Ok("ok 1 demos".to_string()));
    fs::write(root.join("target/demos/part-01/note"), "left over").expect("note");
    assert_eq!(check(&root), Ok("ok 1 demos".to_string()));
}

#[test]
fn a_step_sees_the_copy_and_nothing_else() {
    // `cargo test` sets this name, so it is there to leak.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let step = "echo [$CARGO_MANIFEST_DIR]; git rm -q --cached note; rm note; exit 3";
    let root = repo("alone", step, &format!("$ {step}\n[]\n[exit 3]\n"));
    assert_eq!(check(&root), Ok("ok 1 demos".to_string()));
    git(&root, &["ls-files", "--error-unmatch", "note"]);
    let step = "cat note; echo x > demos/part/01/commands.out; exit 3";
    let root = repo("writes", step, &format!("$ {step}\nhello\n[exit 3]\n"));
    assert_eq!(check(&root), Ok("ok 1 demos".to_string()));
}

#[test]
fn every_fault_is_red() {
    let red = |root: &Path, says: &str| {
        let fault = check(root).expect_err(says);
        assert!(fault.contains(says), "{says}: {fault}");
    };
    red(&repo("other", STEP, "$ x\n"), "commands.out is not");
    red(&repo("exit", "true", OUT), "step a: exit 0");
    red(&repo("slow", "sleep 9", OUT), "step a: exit 124");
    let root = repo("disk", STEP, "$ x\n");
    fs::write(root.join("demos/part/01/commands.out"), OUT).expect("out");
    red(&root, "commands.out is not");
    fs::create_dir(root.join("demos/empty")).expect("folder");
    red(&root, "empty: no demo");
    fs::rename(root.join("demos/empty"), root.join("demos/a-b")).expect("moved");
    red(&root, "a-b: not a folder");
    fs::remove_dir(root.join("demos/a-b")).expect("removed");
    std::os::unix::fs::symlink("part", root.join("demos/link")).expect("link");
    red(&root, "link: not a folder");
    let root = repo("unstaged", STEP, OUT);
    git(&root, &["rm", "-q", "--cached", "note"]);
    red(&root, "commands.out is not");
    fs::remove_dir_all(root.join(".git")).expect("no git");
    fs::write(root.join(".git"), "").expect("broken git");
    assert!(check(&root).is_err());
    fs::remove_file(root.join("demos/part/01/commands.out")).expect("removed");
    assert!(check(&root).is_err());
    fs::write(root.join("demos/part/stray"), "").expect("stray");
    red(&root, "not a folder");
    fs::remove_dir_all(root.join("demos/part")).expect("removed");
    red(&root, "no demo");
    fs::remove_dir(root.join("demos")).expect("removed");
    assert!(check(&root).is_err());
}

#[test]
fn a_link_out_of_the_copy_is_red() {
    let red = |root: &Path| {
        let fault = check(root).expect_err("a link");
        assert!(fault.contains("leads out of the copy"), "{fault}");
    };
    let root = repo("read", STEP, OUT);
    let out = root.join("demos/part/01/commands.out");
    fs::rename(&out, root.with_extension("out")).expect("moved");
    let away = root.with_extension("out");
    std::os::unix::fs::symlink(away, &out).expect("link");
    git(&root, &["add", "-A"]);
    red(&root);
    // The first step makes the link, so it is not there when the demo is read.
    let root = repo("made", "rm -r sub; ln -s / sub; exit 3", OUT);
    let steps = root.join("demos/part/01/steps.toml");
    let text = fs::read_to_string(&steps).expect("steps");
    let (head, first) = text.split_once("[[step]]").expect("a step");
    let first = first.replace("rm -r sub", "cd ..; rm -r sub");
    let head = head.replace("workdir = \".\"", "workdir = \"sub\"");
    fs::write(&steps, format!("{head}[[step]]{first}[[step]]{first}")).expect("steps");
    fs::create_dir(root.join("sub")).expect("folder");
    fs::write(root.join("sub/file"), "").expect("file");
    git(&root, &["add", "-A"]);
    red(&root);
}

/// As a git hook starts it: git names its own repository to every program below it.
#[test]
fn the_repository_of_a_hook_stays_as_it_is() {
    let step = "git ls-files | wc -l; echo ${TMPDIR##*/}; exit 3";
    let root = repo(
        "hook",
        step,
        &format!("$ {step}\n3\npart-01.tmp\n[exit 3]\n"),
    );
    let index = || fs::read(root.join(".git/index")).expect("index");
    let before = index();
    let mut hook = Command::new(env!("CARGO_BIN_EXE_check"));
    hook.arg("demos").current_dir(&root);
    hook.env("GIT_DIR", root.join(".git"))
        .env("GIT_WORK_TREE", &root);
    hook.env("GIT_INDEX_FILE", root.join(".git/index"))
        .env("TMPDIR", "/nowhere");
    let objects = root.join("objects");
    fs::create_dir(&objects).expect("folder");
    hook.env("GIT_OBJECT_DIRECTORY", &objects);
    hook.env(
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        root.join(".git/objects"),
    );
    let done = hook.output().expect("checks");
    assert!(done.status.success(), "{done:?}");
    assert!(before == index(), "the index was written");
    assert!(fs::read_dir(&objects).expect("folder").next().is_none());
}

#[test]
fn a_link_as_the_temporary_folder_is_red() {
    let step = "rm -r $TMPDIR; ln -s / $TMPDIR; exit 3";
    let root = repo("temporary", step, OUT);
    let steps = root.join("demos/part/01/steps.toml");
    let text = fs::read_to_string(&steps).expect("steps");
    let (_, first) = text.split_once("[[step]]").expect("a step");
    fs::write(&steps, format!("{text}\n[[step]]{first}")).expect("steps");
    git(&root, &["add", "-A"]);
    let fault = check(&root).expect_err("a link");
    assert!(fault.contains("temporary folder is a link"), "{fault}");
}

#[test]
fn a_file_that_cannot_be_read_or_written_is_red() {
    let red = |root: &Path, says: &str| {
        let fault = check(root).expect_err(says);
        assert!(fault.contains(says), "{says}: {fault}");
    };
    let root = repo("missing", STEP, OUT);
    git(&root, &["rm", "-q", "-f", "demos/part/01/commands.out"]);
    red(&root, "commands.out: ");
    let root = repo("bytes", STEP, OUT);
    fs::write(root.join("demos/part/01/commands.out"), b"\xff").expect("out");
    git(&root, &["add", "-A"]);
    red(&root, "valid UTF-8");
    // A file where the copy, or a folder where the output, must go.
    let root = repo("target", STEP, OUT);
    fs::write(root.join("target"), "").expect("file");
    red(&root, "part-01.tmp: ");
    let root = repo("taken", STEP, OUT);
    fs::create_dir_all(root.join("target/demos/part-01.out")).expect("folder");
    red(&root, "part-01.out: ");
    let root = repo("no-folder", STEP, OUT);
    fs::create_dir_all(root.join("target/demos")).expect("folder");
    fs::write(root.join("target/demos/part-01"), "").expect("file");
    red(&root, "target/demos/part-01: ");
    let root = repo("gone", "rm -r $TMPDIR; exit 3", OUT);
    let steps = root.join("demos/part/01/steps.toml");
    let text = fs::read_to_string(&steps).expect("steps");
    let (_, first) = text.split_once("[[step]]").expect("a step");
    fs::write(&steps, format!("{text}[[step]]{first}")).expect("steps");
    git(&root, &["add", "-A"]);
    red(&root, "No such file");
}
