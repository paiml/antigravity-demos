use std::fs;
use std::path::Path;

const SOURCE: &str = "fn main() {\n    week();\n}\n\nfn week() {\n}\n";
const PINS: &str = "fn helper() {\n}\n\n#[test]\nfn week_total() {\n}\n";
const PLAN: &str = "\
# Plan

| step | what | functions | files | changes output | tests |
|---|---|---|---|---|---|
| 1 | Make the library | - | Cargo.toml, core/Cargo.toml, core/src/lib.rs | no | all |
| 2 | Move the total | `main`, `week` | `legacy/src/main.rs` | yes | `week_total` |
";

fn check(name: &str, plan: &str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("plan-{name}"));
    for (file, text) in [
        ("plan.md", plan),
        ("start/Cargo.toml", ""),
        ("start/legacy/src/main.rs", SOURCE),
        ("start/legacy/tests/pins.rs", PINS),
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, text).expect("file");
    }
    checks::run(&root, &["plan", "plan.md", "start"])
}

#[test]
fn a_plan_that_names_what_exists_passes() {
    assert_eq!(check("right", PLAN), Ok("ok 2 steps".to_string()));
}

#[test]
fn every_wrong_plan_is_red() {
    for (from, to, says) in [
        ("`main`, `week`", "`main`, `weak`", "no such function: weak"),
        ("`main`, `week`", "", "no such function: "),
        ("Cargo.toml", "Cargo.lock", "no such file: Cargo.lock"),
        ("core/src/lib.rs", "core/../x.rs", "no such file: core/"),
        ("core/src/lib.rs", "core/notes", "no such file: core/notes"),
        ("`week_total`", "`helper`", "no such test: helper"),
        ("`week_total`", "", "no such test: "),
        ("| yes |", "| maybe |", "yes or no: maybe"),
        ("| yes |", "|", "not six cells"),
        ("| step |", "| row |", "no step"),
    ] {
        let plan = PLAN.replace(from, to);
        assert!(plan != PLAN, "{from}");
        let fault = check("wrong", &plan).expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    assert!(checks::run(Path::new("nowhere"), &["plan", "a", "b"]).is_err());
}
