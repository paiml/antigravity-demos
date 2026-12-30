//! What the tool prints, command by command, and what it writes to the data file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LOG: &str = "\
2026-03-05;squat;5;5;82.5
2026-03-02;squat;5;5;80
2026-03-04;bench-press;3;8;135lb
2026-03-09;squat;5;5;175lb
2026-03-08;row;4;10;50
";

/// A folder of its own for each test, with `log` as the data file.
fn folder(name: &str, log: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("folder");
    fs::write(dir.join("log.csv"), log).expect("log");
    dir
}

/// Run the tool on `file` in `dir`: the exit code, then everything it printed.
fn on(dir: &Path, file: &str, line: &str) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_workout"))
        .args(line.split_whitespace())
        .env("WORKOUT_FILE", file)
        .current_dir(dir)
        .output()
        .expect("runs");
    let text = [out.stdout, out.stderr].concat();
    let code = out.status.code().expect("exit code");
    (code, String::from_utf8(text).expect("text"))
}

fn run(dir: &Path, line: &str) -> (i32, String) {
    on(dir, "log.csv", line)
}

fn ok(text: &str) -> (i32, String) {
    (0, text.to_string())
}

#[test]
fn log_adds_one_line() {
    let dir = folder("log", "");
    assert_eq!(
        run(&dir, "log squat --sets 5x5 --kg 80 --on 2026-03-02"),
        ok("logged squat 5x5 80 kg on 2026-03-02\n")
    );
    assert_eq!(
        run(&dir, "log squat --sets 3x8 --lb 175.5 --on 2028-02-29"),
        ok("logged squat 3x8 175.5 lb on 2028-02-29\n")
    );
    let log = fs::read_to_string(dir.join("log.csv")).expect("log");
    assert_eq!(
        log,
        "2026-03-02;squat;5;5;80\n2028-02-29;squat;3;8;175.5lb\n"
    );
}

#[test]
fn show_groups_by_week() {
    let dir = folder("show", LOG);
    assert_eq!(
        run(&dir, "show squat"),
        ok(
            "squat\nweek of 2026-03-02\n  2026-03-02  5x5  80 kg\n  2026-03-05  5x5  82.5 kg\n\
            week of 2026-03-09\n  2026-03-09  5x5  175 lb\n3 sessions\n"
        )
    );
    let json = run(&dir, "show squat --json").1;
    assert!(json.starts_with("{\"exercise\":\"squat\",\"sessions\":[{\"date\":\"2026-03-02\",\"week\":\"2026-03-02\",\"sets\":5,\"reps\":5,\"weight\":80,\"unit\":\"kg\"},{"));
    assert!(json.ends_with("\"weight\":175,\"unit\":\"lb\"}]}\n"));
    assert_eq!(
        on(&dir, "none.csv", "show squat"),
        ok("squat\n0 sessions\n")
    );
}

#[test]
fn a_wrong_command_line_says_why() {
    let dir = folder("usage", LOG);
    for (line, says) in [
        ("", "usage:"),
        ("log squat --sets", "--sets needs a value"),
        ("log squat --kg", "--kg needs a value"),
        ("log squat --lb", "--lb needs a value"),
        ("log squat --on", "--on needs a value"),
        ("log squat row", "unknown argument: row"),
        ("log Squat", "bad exercise: Squat"),
        ("log squat --sets 5", "bad sets: 5"),
        ("log squat --sets 5x5", "give --kg or --lb"),
        ("log squat --sets 5x5 --kg 0", "bad weight: 0"),
        ("log squat --sets 5x5 --kg 80 --on today", "bad date: today"),
        ("show", "bad exercise: "),
        ("show squat --all", "unknown argument: --all"),
    ] {
        let (code, text) = run(&dir, line);
        assert_eq!(code, 2, "{line}");
        assert!(text.starts_with(says), "{line}: {text}");
    }
}
