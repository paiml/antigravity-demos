use checks::steps::read;

const GOOD: &str = r#"
schema_version = 1
demo = "refactor-01"
tier = "local"
[environment]
network = "none"
workdir = "."
cols = 100
rows = 30
env = { LC_ALL = "C" }
[[step]]
id = "a"
kind = "run"
type = "ls"
exit = 0
timeout_s = 9
"#;

#[test]
fn a_file_in_the_known_form_is_read() {
    let demo = read(GOOD, "refactor-01").expect("reads");
    assert_eq!((demo.steps[0].line.as_str(), demo.steps[0].exit), ("ls", 0));
    assert_eq!(demo.environment.env["LC_ALL"], "C");
}

#[test]
fn every_other_form_is_red() {
    for (from, to, says) in [
        ("exit = 0", "exit = 0\nskip = true", "unknown field"),
        ("exit = 0", "", "missing field"),
        ("\"run\"", "\"start\"", "unknown variant"),
        ("version = 1", "version = 2", "not version 1"),
        ("refactor-01", "refactor-02", "not version 1"),
        ("\"ls\"", "\" \"", "step a: not one"),
        ("\"ls\"", "\"ls\\nrm x\"", "step a: not one"),
        ("= 9", "= 0", "step a: no time limit"),
        ("\".\"", "\"/tmp\"", "workdir is not inside"),
        ("\".\"", "\"a/../..\"", "workdir is not inside"),
        ("LC_ALL", "PATH", "not free"),
        ("LC_ALL", "GIT_DIR", "not free"),
        ("LC_ALL", "SHELLOPTS", "not free"),
        ("LC_ALL", "RUSTC_WRAPPER", "not free"),
        ("\"none\"", "\"some\"", "unknown variant"),
        ("\"none\"", "\"full\"", "without a reason"),
        ("[[step]]", "[other]", "unknown field"),
    ] {
        let text = GOOD.replace(from, to);
        assert!(text != GOOD, "{from}");
        let fault = read(&text, "refactor-01").expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    let head = GOOD.split("[[step]]").next().expect("head");
    let none = format!("step = []\n{head}");
    assert!(read(&none, "refactor-01").is_err_and(|e| e == "no step"));
}
