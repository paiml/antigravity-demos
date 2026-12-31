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
fn week_adds_up_the_weight() {
    let dir = folder("week", LOG);
    // 135 lb are 61.2 kg: 2000 + 1469.6 + 2062.5 + 2000.
    assert_eq!(
        run(&dir, "week --of 2026-03-08"),
        ok(
            "week 2026-03-02 to 2026-03-08\n  2026-03-02  squat  5x5  80 kg\n  \
            2026-03-04  bench-press  3x8  135 lb\n  2026-03-05  squat  5x5  82.5 kg\n  \
            2026-03-08  row  4x10  50 kg\n4 sessions, 7532.1 kg moved\n"
        )
    );
    let json = run(&dir, "week --json --of 2026-03-04").1;
    assert!(json.starts_with("{\"from\":\"2026-03-02\",\"to\":\"2026-03-08\",\"sessions\":[{\"date\":\"2026-03-02\",\"exercise\":\"squat\",\"sets\":5,\"reps\":5,\"weight\":80,\"unit\":\"kg\"},{"));
    assert!(json.ends_with("],\"count\":4,\"total_kg\":7532.1}\n"));
}

#[test]
fn best_compares_in_kilos() {
    let dir = folder("best", LOG);
    assert_eq!(
        run(&dir, "best"),
        ok("bench-press  135 lb  3x8  2026-03-04  week of 2026-03-02\n\
            row  50 kg  4x10  2026-03-08  week of 2026-03-02\n\
            squat  82.5 kg  5x5  2026-03-05  week of 2026-03-02\n")
    );
    let json = run(&dir, "best --json").1;
    assert!(json.starts_with("[{\"exercise\":\"bench-press\",\"date\":\"2026-03-04\",\"week\":\"2026-03-02\",\"sets\":3,\"reps\":8,\"weight\":135,\"unit\":\"lb\"},{"));
    assert!(json.ends_with("\"unit\":\"kg\"}]\n"));
    assert_eq!(on(&dir, "none.csv", "best"), ok("nothing logged\n"));
}

#[test]
fn every_command_finds_the_same_monday() {
    for (date, monday) in [
        ("1970-01-01", "1969-12-29"),
        ("2024-03-01", "2024-02-26"),
        ("2024-12-31", "2024-12-30"),
        ("2025-03-02", "2025-02-24"),
        ("2026-01-01", "2025-12-29"),
        ("2026-05-02", "2026-04-27"),
    ] {
        let dir = folder("monday", &format!("{date};squat;5;5;80\n"));
        let week = format!("week of {monday}\n");
        assert!(run(&dir, "show squat").1.contains(&week), "show {date}");
        assert!(run(&dir, "best").1.ends_with(&week), "best {date}");
        let of = run(&dir, &format!("week --of {date}")).1;
        assert!(of.starts_with(&format!("week {monday} to ")), "week {date}");
        assert!(of.contains("1 sessions"), "week {date}");
    }
}

#[test]
fn import_names_the_bad_lines() {
    let dir = folder("import", "");
    let input = "date,exercise,sets,weight\n\n2026-03-02,squat,5x5,80kg\n2026-03-03,row,4x10,110lb\n\
                 2026-03-04,row,4x10,50\n2026-02-30,row,4x10,50\n2026-03-04,Row,4x10,50\n\
                 2026-03-04,row,ten,50\n2026-03-04,row,4x10,heavy\n2026-03-04,row\n";
    fs::write(dir.join("in.csv"), input).expect("input");
    assert_eq!(
        run(&dir, "import in.csv"),
        (1, "imported 3, skipped 5\nline 6: bad date: 2026-02-30\nline 7: bad exercise: Row\n\
             line 8: bad sets: ten\nline 9: bad weight: heavy\nline 10: needs 4 fields: 2026-03-04,row\n".to_string())
    );
    let log = fs::read_to_string(dir.join("log.csv")).expect("log");
    assert_eq!(
        log,
        "2026-03-02;squat;5;5;80\n2026-03-03;row;4;10;110lb\n2026-03-04;row;4;10;50\n"
    );
    fs::write(dir.join("good.csv"), "2026-03-02,squat,5x5,80kg\n").expect("input");
    assert_eq!(run(&dir, "import good.csv"), ok("imported 1, skipped 0\n"));
}

#[test]
fn purge_deletes_what_is_older() {
    let dir = folder("purge", LOG);
    assert_eq!(
        run(&dir, "purge --before 2026-03-05"),
        ok("purged 2, kept 3\n")
    );
    let log = fs::read_to_string(dir.join("log.csv")).expect("log");
    assert_eq!(
        log,
        "2026-03-05;squat;5;5;82.5\n2026-03-09;squat;5;5;175lb\n2026-03-08;row;4;10;50\n"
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
        ("week --of", "--of needs a value"),
        ("week 1", "unknown argument: 1"),
        ("week --of 2026-04-31", "bad date: 2026-04-31"),
        ("week --of 2026-01-32", "bad date: 2026-01-32"),
        ("week --of 2028-02-30", "bad date: 2028-02-30"),
        ("week --of 2026-02-29", "bad date: 2026-02-29"),
        ("best --of", "unknown argument: --of"),
        ("import", "import needs a file"),
        ("import a b", "unknown argument: b"),
        ("purge --before", "--before needs a value"),
        ("purge now", "unknown argument: now"),
        ("purge", "bad date: "),
    ] {
        let (code, text) = run(&dir, line);
        assert_eq!(code, 2, "{line}");
        assert!(text.starts_with(says), "{line}: {text}");
    }
}

#[test]
fn a_file_that_does_not_work_says_why() {
    let dir = folder("files", "");
    fs::write(dir.join("short.csv"), "2026-03-02;squat\n").expect("log");
    fs::write(dir.join("zero.csv"), "2026-03-02;squat;5;5;x\n").expect("log");
    fs::write(dir.join("in.csv"), "2026-03-02,squat,5x5,80\n").expect("input");
    for line in [
        "show squat",
        "week --of 2026-03-02",
        "best",
        "purge --before 2026-03-02",
    ] {
        for (file, says) in [
            ("short.csv", "short.csv: line 1 is broken\n"),
            ("zero.csv", "zero.csv: line 1 is broken\n"),
            (".", "cannot read .\n"),
        ] {
            assert_eq!(on(&dir, file, line), (1, says.to_string()), "{line}");
        }
    }
    let no = (1, "cannot write no/log.csv\n".to_string());
    for line in [
        "log squat --sets 5x5 --kg 80 --on 2026-03-02",
        "import in.csv",
    ] {
        assert_eq!(on(&dir, "no/log.csv", line), no, "{line}");
    }
    // Nothing to delete is nothing to write.
    let none = (0, "purged 0, kept 0\n".to_string());
    assert_eq!(on(&dir, "no/log.csv", "purge --before 2026-03-02"), none);
    assert_eq!(
        run(&dir, "import no.csv"),
        (1, "cannot read no.csv\n".to_string())
    );
}

#[test]
fn import_reads_standard_input() {
    let dir = folder("pipe", "");
    let line = |input: &str| {
        let tool = env!("CARGO_BIN_EXE_workout");
        let out = Command::new("sh")
            .args(["-c", &format!("printf '{input}' | '{tool}' import -")])
            .env("WORKOUT_FILE", "log.csv")
            .current_dir(&dir)
            .output()
            .expect("runs");
        String::from_utf8([out.stdout, out.stderr].concat()).expect("text")
    };
    assert_eq!(
        line("2026-03-02,squat,5x5,80kg\\nx\\n"),
        "imported 1, skipped 1\nline 2: needs 4 fields: x\n"
    );
    let log = fs::read_to_string(dir.join("log.csv")).expect("log");
    assert_eq!(log, "2026-03-02;squat;5;5;80\n");
    assert_eq!(line("\\377"), "cannot read -\n");
}

#[test]
fn without_a_name_the_data_file_is_in_this_folder() {
    let dir = folder("default", "");
    let done = Command::new(env!("CARGO_BIN_EXE_workout"))
        .args(["log", "squat", "--sets", "5x5", "--kg", "80"])
        .args(["--on", "2026-03-02"])
        .env_remove("WORKOUT_FILE")
        .current_dir(&dir)
        .status();
    assert!(done.expect("runs").success());
    let log = fs::read_to_string(dir.join("workouts.csv")).expect("log");
    assert_eq!(log, "2026-03-02;squat;5;5;80\n");
}

#[test]
fn log_says_what_is_wrong_with_the_data_file() {
    let dir = folder("log-files", "");
    fs::write(dir.join("short.csv"), "2026-03-02;squat\n").expect("log");
    for (file, says) in [
        ("short.csv", "short.csv: line 1 is broken\n"),
        (".", "cannot read .\n"),
        ("no/log.csv", "cannot write no/log.csv\n"),
    ] {
        let said = on(&dir, file, "log squat --sets 5x5 --kg 80 --on 2026-03-02");
        assert_eq!(said, (1, says.to_string()));
    }
}
