use checks::shell::run;
use std::path::Path;
use std::process::Command;

#[test]
fn a_command_gives_both_streams_and_the_code() {
    let ran = run(
        Path::new("."),
        &["sh", "-c", "echo out; echo err >&2; exit 3"],
    )
    .expect("runs");
    assert_eq!((ran.code, ran.text.as_str()), (3, "out\nerr\n"));
    assert!(run(Path::new("."), &["sh", "-c", "kill -9 $$"]).is_err());
    let ran = run(Path::new("."), &["echo", "$HOME; true"]).expect("runs");
    assert_eq!(ran.text, "$HOME; true\n");
    for words in [&[][..], &["-a"], &["no-such-program"]] {
        assert!(run(Path::new("."), words).is_err());
    }
    assert!(run(Path::new("no/such/folder"), &["true"]).is_err());
}

#[test]
fn the_program_is_green_or_red() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("program");
    std::fs::create_dir_all(&root).expect("folder");
    let check = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_check"))
            .args(args)
            .current_dir(&root)
            .output()
            .expect("runs")
    };
    for words in [&[][..], &["no-such-check"]] {
        let usage = check(words);
        assert!(!usage.status.success());
        assert!(String::from_utf8_lossy(&usage.stderr).starts_with("RED usage"));
    }
    assert!(!check(&["contracts"]).status.success());
    assert!(check(&["help"]).status.success());
}
