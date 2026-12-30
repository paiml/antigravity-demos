use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

const BIN: &str = env!("CARGO_BIN_EXE_workout-old");

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new(label: &str) -> Self {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("workout_old_pins_{pid}_{id}_{label}"));
        fs::create_dir_all(&path).expect("create test temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn file(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    fn write_file(&self, name: &str, contents: &str) -> PathBuf {
        let p = self.file(name);
        fs::write(&p, contents).expect("write fixture file");
        p
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct RunResult {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run_with_file(workout_file: &Path, args: &[&str], stdin_data: Option<&str>) -> RunResult {
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .env("WORKOUT_FILE", workout_file)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if stdin_data.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }

    let mut child = cmd.spawn().expect("spawn workout-old");
    if let Some(data) = stdin_data {
        let mut stdin = child.stdin.take().expect("open child stdin");
        stdin
            .write_all(data.as_bytes())
            .expect("write to child stdin");
    }

    let out = child.wait_with_output().expect("wait for workout-old");
    RunResult {
        code: out.status.code(),
        stdout: String::from_utf8(out.stdout).expect("stdout utf-8"),
        stderr: String::from_utf8(out.stderr).expect("stderr utf-8"),
    }
}

fn assert_run(
    res: &RunResult,
    expected_code: i32,
    expected_stdout: &str,
    expected_stderr: &str,
) {
    assert_eq!(res.code, Some(expected_code), "unexpected exit code");
    assert_eq!(res.stdout, expected_stdout, "unexpected stdout");
    assert_eq!(res.stderr, expected_stderr, "unexpected stderr");
}

const USAGE_STDERR: &str = "\
usage:
  workout log <exercise> --sets 5x5 --kg 80 --on <date>
  workout log <exercise> --sets 5x5 --lb 175 --on <date>
  workout show <exercise> [--json]
  workout week --of <date> [--json]
  workout best [--json]
  workout import <file.csv or ->
  workout purge --before <date>
";

// ============================================================================
// main() dispatch and usage
// ============================================================================

#[test]
fn usage_when_no_args_or_unknown_command() {
    let dir = TestDir::new("usage");
    let wf = dir.file("workouts.csv");

    let no_args = run_with_file(&wf, &[], None);
    assert_run(&no_args, 2, "", USAGE_STDERR);

    let unknown = run_with_file(&wf, &["nope"], None);
    assert_run(&unknown, 2, "", USAGE_STDERR);
}

// ============================================================================
// log
// ============================================================================

#[test]
fn log_kg_and_lb_creates_appends_and_normalizes_numbers() {
    let dir = TestDir::new("log_ok");
    let wf = dir.file("workouts.csv");

    let r1 = run_with_file(
        &wf,
        &["log", "squat", "--sets", "5x5", "--kg", "80", "--on", "2025-01-06"],
        None,
    );
    assert_run(&r1, 0, "logged squat 5x5 80 kg on 2025-01-06\n", "");

    // Exercise name placed after flags, lb with decimal
    let r2 = run_with_file(
        &wf,
        &[
            "log",
            "--sets",
            "3x8",
            "--lb",
            "175.5",
            "--on",
            "2025-01-08",
            "bench-press-2",
        ],
        None,
    );
    assert_run(
        &r2,
        0,
        "logged bench-press-2 3x8 175.5 lb on 2025-01-08\n",
        "",
    );

    // Boundary values: 1x1, 99x99, 1970-01-01, 2099-12-31, leap days 2024-02-29 & 2000-02-29, 80.0 -> 80
    let r3 = run_with_file(
        &wf,
        &["log", "row", "--sets", "1x1", "--kg", "0.5", "--on", "1970-01-01"],
        None,
    );
    assert_run(&r3, 0, "logged row 1x1 0.5 kg on 1970-01-01\n", "");

    let r4 = run_with_file(
        &wf,
        &[
            "log",
            "deadlift",
            "--sets",
            "99x99",
            "--kg",
            "999.5",
            "--on",
            "2099-12-31",
        ],
        None,
    );
    assert_run(
        &r4,
        0,
        "logged deadlift 99x99 999.5 kg on 2099-12-31\n",
        "",
    );

    let r5 = run_with_file(
        &wf,
        &[
            "log",
            "ohp",
            "--sets",
            "3x5",
            "--kg",
            "80.0",
            "--on",
            "2024-02-29",
        ],
        None,
    );
    assert_run(&r5, 0, "logged ohp 3x5 80 kg on 2024-02-29\n", "");

    let r6 = run_with_file(
        &wf,
        &[
            "log",
            "ohp",
            "--sets",
            "3x5",
            "--lb",
            "135.0",
            "--on",
            "2000-02-29",
        ],
        None,
    );
    assert_run(&r6, 0, "logged ohp 3x5 135 lb on 2000-02-29\n", "");

    // 30-day month upper boundary (day 30)
    let r7 = run_with_file(
        &wf,
        &[
            "log",
            "curl",
            "--sets",
            "4x12",
            "--kg",
            "15",
            "--on",
            "2025-04-30",
        ],
        None,
    );
    assert_run(&r7, 0, "logged curl 4x12 15 kg on 2025-04-30\n", "");

    // Non-leap February upper boundary (day 28)
    let r8 = run_with_file(
        &wf,
        &[
            "log",
            "curl",
            "--sets",
            "3x10",
            "--kg",
            "12.5",
            "--on",
            "2025-02-28",
        ],
        None,
    );
    assert_run(&r8, 0, "logged curl 3x10 12.5 kg on 2025-02-28\n", "");

    let saved = fs::read_to_string(&wf).expect("read logged file");
    assert_eq!(
        saved,
        "\
2025-01-06;squat;5;5;80
2025-01-08;bench-press-2;3;8;175.5lb
1970-01-01;row;1;1;0.5
2099-12-31;deadlift;99;99;999.5
2024-02-29;ohp;3;5;80
2000-02-29;ohp;3;5;135lb
2025-04-30;curl;4;12;15
2025-02-28;curl;3;10;12.5
"
    );
}

#[test]
fn log_argument_errors() {
    let dir = TestDir::new("log_args");
    let wf = dir.file("workouts.csv");

    assert_run(
        &run_with_file(&wf, &["log", "squat", "--sets"], None),
        2,
        "",
        "--sets needs a value\n",
    );
    assert_run(
        &run_with_file(&wf, &["log", "squat", "--kg"], None),
        2,
        "",
        "--kg needs a value\n",
    );
    assert_run(
        &run_with_file(&wf, &["log", "squat", "--lb"], None),
        2,
        "",
        "--lb needs a value\n",
    );
    assert_run(
        &run_with_file(&wf, &["log", "squat", "--on"], None),
        2,
        "",
        "--on needs a value\n",
    );
    assert_run(
        &run_with_file(&wf, &["log", "squat", "--bogus"], None),
        2,
        "",
        "unknown argument: --bogus\n",
    );
    assert_run(
        &run_with_file(&wf, &["log", "squat", "bench"], None),
        2,
        "",
        "unknown argument: bench\n",
    );
}

#[test]
fn log_validation_errors() {
    let dir = TestDir::new("log_val");
    let wf = dir.file("workouts.csv");

    // Exercise name validation
    assert_run(
        &run_with_file(
            &wf,
            &["log", "--sets", "5x5", "--kg", "80", "--on", "2025-01-06"],
            None,
        ),
        2,
        "",
        "bad exercise: \n",
    );
    assert_run(
        &run_with_file(
            &wf,
            &["log", "Squat", "--sets", "5x5", "--kg", "80", "--on", "2025-01-06"],
            None,
        ),
        2,
        "",
        "bad exercise: Squat\n",
    );
    assert_run(
        &run_with_file(
            &wf,
            &[
                "log",
                "bench_press",
                "--sets",
                "5x5",
                "--kg",
                "80",
                "--on",
                "2025-01-06",
            ],
            None,
        ),
        2,
        "",
        "bad exercise: bench_press\n",
    );

    // Sets validation
    for bad_sets in ["", "5", "5x5x5", "0x5", "5x0", "100x5", "5x100", "axb"] {
        let res = run_with_file(
            &wf,
            &[
                "log",
                "squat",
                "--sets",
                bad_sets,
                "--kg",
                "80",
                "--on",
                "2025-01-06",
            ],
            None,
        );
        assert_run(&res, 2, "", &format!("bad sets: {bad_sets}\n"));
    }

    // Unit mutual exclusion
    assert_run(
        &run_with_file(
            &wf,
            &["log", "squat", "--sets", "5x5", "--on", "2025-01-06"],
            None,
        ),
        2,
        "",
        "give --kg or --lb\n",
    );
    assert_run(
        &run_with_file(
            &wf,
            &[
                "log",
                "squat",
                "--sets",
                "5x5",
                "--kg",
                "80",
                "--lb",
                "175",
                "--on",
                "2025-01-06",
            ],
            None,
        ),
        2,
        "",
        "give --kg or --lb\n",
    );

    // Weight bounds
    for bad_w in ["0", "-5", "1000", "abc"] {
        let res_kg = run_with_file(
            &wf,
            &[
                "log",
                "squat",
                "--sets",
                "5x5",
                "--kg",
                bad_w,
                "--on",
                "2025-01-06",
            ],
            None,
        );
        assert_run(&res_kg, 2, "", &format!("bad weight: {bad_w}\n"));

        let res_lb = run_with_file(
            &wf,
            &[
                "log",
                "squat",
                "--sets",
                "5x5",
                "--lb",
                bad_w,
                "--on",
                "2025-01-06",
            ],
            None,
        );
        assert_run(&res_lb, 2, "", &format!("bad weight: {bad_w}\n"));
    }
}

#[test]
fn log_date_validation_errors() {
    let dir = TestDir::new("log_dates");
    let wf = dir.file("workouts.csv");

    let bad_dates = [
        "",
        "2025-1-1",
        "2025/01/01",
        "1969-12-31",
        "2100-01-01",
        "2025-00-10",
        "2025-13-10",
        "2025-01-00",
        "2025-01-32",
        "2024-02-30",
        "2025-02-29",
        "2025-04-31",
    ];
    for d in bad_dates {
        let res = run_with_file(
            &wf,
            &["log", "squat", "--sets", "5x5", "--kg", "80", "--on", d],
            None,
        );
        assert_run(&res, 2, "", &format!("bad date: {d}\n"));
    }
}

#[test]
fn log_cannot_write() {
    let dir = TestDir::new("log_unwritable");
    let wf = dir.path().join("no-such-dir").join("workouts.csv");

    let res = run_with_file(
        &wf,
        &[
            "log",
            "squat",
            "--sets",
            "5x5",
            "--kg",
            "80",
            "--on",
            "2025-01-06",
        ],
        None,
    );
    assert_run(&res, 1, "", &format!("cannot write {}\n", wf.display()));
}

#[test]
fn log_quirk_appends_without_newline_if_file_lacks_trailing_newline() {
    let dir = TestDir::new("log_no_trailing_nl");
    let wf = dir.write_file("workouts.csv", "2025-01-06;squat;5;5;80");

    let res = run_with_file(
        &wf,
        &[
            "log",
            "bench",
            "--sets",
            "3x5",
            "--kg",
            "60",
            "--on",
            "2025-01-07",
        ],
        None,
    );
    assert_run(&res, 0, "logged bench 3x5 60 kg on 2025-01-07\n", "");

    // Pin current behavior: concatenates directly onto line 1, producing a broken line.
    let saved = fs::read_to_string(&wf).expect("read corrupted file");
    assert_eq!(saved, "2025-01-06;squat;5;5;802025-01-07;bench;3;5;60\n");

    let show_res = run_with_file(&wf, &["show", "squat"], None);
    assert_run(
        &show_res,
        1,
        "",
        &format!("{}: line 1 is broken\n", wf.display()),
    );
}

// ============================================================================
// show
// ============================================================================

#[test]
fn show_text_and_json_sorting_week_borders_and_units() {
    let dir = TestDir::new("show_ok");
    // Unsorted dates, mixed exercises, kg and lb, and week borders:
    // - 2025-01-05 (Sun) -> week of 2024-12-30 (Jan date whose Monday is in Dec)
    // - 2025-01-06 (Mon) -> week of 2025-01-06 (first day of week, Jan -> Jan)
    // - 2025-01-08 (Wed) -> week of 2025-01-06 (same week)
    // - 2025-01-12 (Sun) -> week of 2025-01-06 (last day of week)
    // - 2025-01-13 (Mon) -> week of 2025-01-13 (first day of next week)
    // - 2025-03-10 (Mon) -> week of 2025-03-10 (m > 2)
    // - 2025-03-16 (Sun) -> week of 2025-03-10 (last day of week)
    let wf = dir.write_file(
        "workouts.csv",
        "\
2025-03-16;squat;3;5;105
2025-01-08;bench;5;5;60
2025-01-12;squat;5;5;185lb
2025-01-05;squat;5;5;75
2025-01-13;squat;3;3;90
2025-03-10;squat;5;5;100
2025-01-06;squat;5;5;80
2025-01-08;squat;4;6;82.5
",
    );

    let text = run_with_file(&wf, &["show", "squat"], None);
    assert_run(
        &text,
        0,
        "\
squat
week of 2024-12-30
  2025-01-05  5x5  75 kg
week of 2025-01-06
  2025-01-06  5x5  80 kg
  2025-01-08  4x6  82.5 kg
  2025-01-12  5x5  185 lb
week of 2025-01-13
  2025-01-13  3x3  90 kg
week of 2025-03-10
  2025-03-10  5x5  100 kg
  2025-03-16  3x5  105 kg
7 sessions
",
        "",
    );

    let json = run_with_file(&wf, &["show", "squat", "--json"], None);
    assert_run(
        &json,
        0,
        "{\"exercise\":\"squat\",\"sessions\":[\
{\"date\":\"2025-01-05\",\"week\":\"2024-12-30\",\"sets\":5,\"reps\":5,\"weight\":75,\"unit\":\"kg\"},\
{\"date\":\"2025-01-06\",\"week\":\"2025-01-06\",\"sets\":5,\"reps\":5,\"weight\":80,\"unit\":\"kg\"},\
{\"date\":\"2025-01-08\",\"week\":\"2025-01-06\",\"sets\":4,\"reps\":6,\"weight\":82.5,\"unit\":\"kg\"},\
{\"date\":\"2025-01-12\",\"week\":\"2025-01-06\",\"sets\":5,\"reps\":5,\"weight\":185,\"unit\":\"lb\"},\
{\"date\":\"2025-01-13\",\"week\":\"2025-01-13\",\"sets\":3,\"reps\":3,\"weight\":90,\"unit\":\"kg\"},\
{\"date\":\"2025-03-10\",\"week\":\"2025-03-10\",\"sets\":5,\"reps\":5,\"weight\":100,\"unit\":\"kg\"},\
{\"date\":\"2025-03-16\",\"week\":\"2025-03-10\",\"sets\":3,\"reps\":5,\"weight\":105,\"unit\":\"kg\"}]}\n",
        "",
    );

    // Single session pins pluralization ("1 sessions")
    let bench = run_with_file(&wf, &["show", "--json", "bench"], None);
    assert_run(
        &bench,
        0,
        "{\"exercise\":\"bench\",\"sessions\":[{\"date\":\"2025-01-08\",\"week\":\"2025-01-06\",\"sets\":5,\"reps\":5,\"weight\":60,\"unit\":\"kg\"}]}\n",
        "",
    );
    let bench_text = run_with_file(&wf, &["show", "bench"], None);
    assert_run(
        &bench_text,
        0,
        "\
bench
week of 2025-01-06
  2025-01-08  5x5  60 kg
1 sessions
",
        "",
    );
}

#[test]
fn show_missing_file_and_no_matches() {
    let dir = TestDir::new("show_empty");
    let missing = dir.file("does-not-exist.csv");

    assert_run(
        &run_with_file(&missing, &["show", "squat"], None),
        0,
        "squat\n0 sessions\n",
        "",
    );
    assert_run(
        &run_with_file(&missing, &["show", "squat", "--json"], None),
        0,
        "{\"exercise\":\"squat\",\"sessions\":[]}\n",
        "",
    );

    let wf = dir.write_file("workouts.csv", "2025-01-06;bench;5;5;60\n");
    assert_run(
        &run_with_file(&wf, &["show", "squat"], None),
        0,
        "squat\n0 sessions\n",
        "",
    );
}

#[test]
fn show_arg_and_file_errors() {
    let dir = TestDir::new("show_err");
    let wf = dir.file("workouts.csv");

    assert_run(
        &run_with_file(&wf, &["show"], None),
        2,
        "",
        "bad exercise: \n",
    );
    assert_run(
        &run_with_file(&wf, &["show", "Squat"], None),
        2,
        "",
        "bad exercise: Squat\n",
    );
    assert_run(
        &run_with_file(&wf, &["show", "squat", "--bogus"], None),
        2,
        "",
        "unknown argument: --bogus\n",
    );
    assert_run(
        &run_with_file(&wf, &["show", "squat", "bench"], None),
        2,
        "",
        "unknown argument: bench\n",
    );

    // Unreadable file (directory)
    assert_run(
        &run_with_file(dir.path(), &["show", "squat"], None),
        1,
        "",
        &format!("cannot read {}\n", dir.path().display()),
    );

    // Wrong field count on line 2
    let broken_fields = dir.write_file(
        "broken_fields.csv",
        "2025-01-06;squat;5;5;80\n2025-01-07;squat;5;5\n",
    );
    assert_run(
        &run_with_file(&broken_fields, &["show", "squat"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_fields.display()),
    );

    // Blank line on line 2
    let blank_line = dir.write_file(
        "blank_line.csv",
        "2025-01-06;squat;5;5;80\n\n2025-01-07;squat;5;5;85\n",
    );
    assert_run(
        &run_with_file(&blank_line, &["show", "squat"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", blank_line.display()),
    );

    // Unparseable / zero numeric fields
    for (idx, bad_line) in [
        "2025-01-07;squat;0;5;80",
        "2025-01-07;squat;5;0;80",
        "2025-01-07;squat;5;5;0",
        "2025-01-07;squat;5;5;0lb",
        "2025-01-07;squat;x;5;80",
        "2025-01-07;squat;5;5;heavy",
    ]
    .iter()
    .enumerate()
    {
        let p = dir.write_file(
            &format!("broken_num_{idx}.csv"),
            &format!("2025-01-06;squat;5;5;80\n{bad_line}\n"),
        );
        assert_run(
            &run_with_file(&p, &["show", "squat"], None),
            1,
            "",
            &format!("{}: line 2 is broken\n", p.display()),
        );
    }
}

// ============================================================================
// week
// ============================================================================

#[test]
fn week_borders_first_and_last_day_text_and_json() {
    let dir = TestDir::new("week_borders");
    // Unsorted entries straddling the borders of week 2025-01-06 (Mon) .. 2025-01-12 (Sun)
    let wf = dir.write_file(
        "workouts.csv",
        "\
2025-01-13;squat;5;5;95
2025-01-12;deadlift;1;5;140
2025-01-05;squat;5;5;75
2025-01-08;bench;3;5;60
2025-01-06;squat;5;5;80
",
    );

    let expected_text = "\
week 2025-01-06 to 2025-01-12
  2025-01-06  squat  5x5  80 kg
  2025-01-08  bench  3x5  60 kg
  2025-01-12  deadlift  1x5  140 kg
3 sessions, 3600.0 kg moved
";

    let expected_json = "{\"from\":\"2025-01-06\",\"to\":\"2025-01-12\",\"sessions\":[\
{\"date\":\"2025-01-06\",\"exercise\":\"squat\",\"sets\":5,\"reps\":5,\"weight\":80,\"unit\":\"kg\"},\
{\"date\":\"2025-01-08\",\"exercise\":\"bench\",\"sets\":3,\"reps\":5,\"weight\":60,\"unit\":\"kg\"},\
{\"date\":\"2025-01-12\",\"exercise\":\"deadlift\",\"sets\":1,\"reps\":5,\"weight\":140,\"unit\":\"kg\"}\
],\"count\":3,\"total_kg\":3600.0}\n";

    // Monday (first day), Thursday (mid-week), Sunday (last day) all resolve to the same week
    for day in ["2025-01-06", "2025-01-09", "2025-01-12"] {
        assert_run(
            &run_with_file(&wf, &["week", "--of", day], None),
            0,
            expected_text,
            "",
        );
        assert_run(
            &run_with_file(&wf, &["week", "--of", day, "--json"], None),
            0,
            expected_json,
            "",
        );
    }

    // Day immediately before Monday (2025-01-05, Sunday) is in the previous week
    assert_run(
        &run_with_file(&wf, &["week", "--of", "2025-01-05"], None),
        0,
        "\
week 2024-12-30 to 2025-01-05
  2025-01-05  squat  5x5  75 kg
1 sessions, 1875.0 kg moved
",
        "",
    );

    // Day immediately after Sunday (2025-01-13, Monday) is in the next week
    assert_run(
        &run_with_file(&wf, &["week", "--of", "2025-01-13"], None),
        0,
        "\
week 2025-01-13 to 2025-01-19
  2025-01-13  squat  5x5  95 kg
1 sessions, 2375.0 kg moved
",
        "",
    );
}

#[test]
fn week_calendar_rollovers_and_missing_file() {
    let dir = TestDir::new("week_rollovers");
    let missing = dir.file("missing.csv");

    // Year rollover backward (m == 0 -> Dec of previous year) and forward (m > 12 -> Jan of next year)
    assert_run(
        &run_with_file(&missing, &["week", "--of", "2025-01-01"], None),
        0,
        "week 2024-12-30 to 2025-01-05\n0 sessions, 0.0 kg moved\n",
        "",
    );

    // Epoch boundary (1970-01-01 is Thursday -> 1969-12-29 to 1970-01-04)
    assert_run(
        &run_with_file(&missing, &["week", "--of", "1970-01-01"], None),
        0,
        "week 1969-12-29 to 1970-01-04\n0 sessions, 0.0 kg moved\n",
        "",
    );

    // Leap year: March 1 walks back into Feb 29 (d = 29) and walks forward across Feb 29
    assert_run(
        &run_with_file(&missing, &["week", "--of", "2024-03-01"], None),
        0,
        "week 2024-02-26 to 2024-03-03\n0 sessions, 0.0 kg moved\n",
        "",
    );

    // Century leap year 2000-02-29 (accepted as valid date, exercises y % 400 == 0)
    assert_run(
        &run_with_file(&missing, &["week", "--of", "2000-02-29"], None),
        0,
        "week 2000-02-28 to 2000-03-05\n0 sessions, 0.0 kg moved\n",
        "",
    );

    // Non-leap February forward rollover (len = 28) and March 1 backward walk into Feb 28
    assert_run(
        &run_with_file(&missing, &["week", "--of", "2025-02-26"], None),
        0,
        "week 2025-02-24 to 2025-03-02\n0 sessions, 0.0 kg moved\n",
        "",
    );
    assert_run(
        &run_with_file(&missing, &["week", "--of", "2025-03-01"], None),
        0,
        "week 2025-02-24 to 2025-03-02\n0 sessions, 0.0 kg moved\n",
        "",
    );

    // 30-day month forward rollover (April -> May, len = 30)
    assert_run(
        &run_with_file(&missing, &["week", "--of", "2025-04-30", "--json"], None),
        0,
        "{\"from\":\"2025-04-28\",\"to\":\"2025-05-04\",\"sessions\":[],\"count\":0,\"total_kg\":0.0}\n",
        "",
    );
}

#[test]
fn week_bug_pin_lb_not_converted_in_total_kg() {
    let dir = TestDir::new("week_lb_bug");
    // BUG PIN: do_week sums `weights[k] * sets[k] * reps[k]` directly without converting
    // pounds to kilograms, even though the output says `kg moved` / `"total_kg"`.
    // - 80 kg * 5 * 5 = 2000
    // - 175 lb * 5 * 5 = 4375 (if converted at 0.45359237, this would be ~1984.5 kg)
    // - mixed total reported today = 2000 + 4375 = 6375.0 kg moved
    let lb_only = dir.write_file("lb_only.csv", "2025-01-06;bench;5;5;175lb\n");
    assert_run(
        &run_with_file(&lb_only, &["week", "--of", "2025-01-06"], None),
        0,
        "\
week 2025-01-06 to 2025-01-12
  2025-01-06  bench  5x5  175 lb
1 sessions, 4375.0 kg moved
",
        "",
    );
    assert_run(
        &run_with_file(&lb_only, &["week", "--of", "2025-01-06", "--json"], None),
        0,
        "{\"from\":\"2025-01-06\",\"to\":\"2025-01-12\",\"sessions\":[\
{\"date\":\"2025-01-06\",\"exercise\":\"bench\",\"sets\":5,\"reps\":5,\"weight\":175,\"unit\":\"lb\"}\
],\"count\":1,\"total_kg\":4375.0}\n",
        "",
    );

    let mixed = dir.write_file(
        "mixed.csv",
        "\
2025-01-06;squat;5;5;80
2025-01-08;bench;5;5;175lb
",
    );
    assert_run(
        &run_with_file(&mixed, &["week", "--of", "2025-01-08"], None),
        0,
        "\
week 2025-01-06 to 2025-01-12
  2025-01-06  squat  5x5  80 kg
  2025-01-08  bench  5x5  175 lb
2 sessions, 6375.0 kg moved
",
        "",
    );
}

#[test]
fn week_arg_date_and_file_errors() {
    let dir = TestDir::new("week_err");
    let wf = dir.file("workouts.csv");

    assert_run(
        &run_with_file(&wf, &["week", "--of"], None),
        2,
        "",
        "--of needs a value\n",
    );
    assert_run(
        &run_with_file(&wf, &["week", "--bogus"], None),
        2,
        "",
        "unknown argument: --bogus\n",
    );

    for bad_date in [
        "",
        "2025-1-1",
        "1969-12-31",
        "2100-01-01",
        "2025-00-10",
        "2025-13-10",
        "2025-01-00",
        "2025-01-32",
        "2025-04-31",
        "2025-02-29",
        "2024-02-30",
    ] {
        let res = if bad_date.is_empty() {
            run_with_file(&wf, &["week"], None)
        } else {
            run_with_file(&wf, &["week", "--of", bad_date], None)
        };
        assert_run(&res, 2, "", &format!("bad date: {bad_date}\n"));
    }

    // Unreadable file (directory)
    assert_run(
        &run_with_file(dir.path(), &["week", "--of", "2025-01-06"], None),
        1,
        "",
        &format!("cannot read {}\n", dir.path().display()),
    );

    // Wrong field count
    let broken_fields = dir.write_file(
        "broken_fields.csv",
        "2025-01-06;squat;5;5;80\n2025-01-07;squat;5\n",
    );
    assert_run(
        &run_with_file(&broken_fields, &["week", "--of", "2025-01-06"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_fields.display()),
    );

    // Unparseable / zero numeric value
    let broken_num = dir.write_file(
        "broken_num.csv",
        "2025-01-06;squat;5;5;80\n2025-01-07;squat;5;5;0lb\n",
    );
    assert_run(
        &run_with_file(&broken_num, &["week", "--of", "2025-01-06"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_num.display()),
    );
}

// ============================================================================
// best
// ============================================================================

#[test]
fn best_text_and_json_lb_conversion_ties_sorting_and_week_borders() {
    let dir = TestDir::new("best_ok");
    // Unsorted dates, non-alphabetical exercises, kg vs lb comparisons, ties, week borders:
    // - squat: 100 kg on 2025-01-12 (Sun) vs 225 lb (102.058... kg) on 2025-01-06 (Mon) -> 225 lb wins!
    // - bench: 80 kg on 2025-01-13 (Mon) vs 80 kg on 2025-01-05 (Sun) vs 170 lb (77.11... kg) -> tie, earlier date 2025-01-05 (week 2024-12-30) wins!
    // - deadlift: 140 kg on 1970-01-01 (Thu -> week 1969-12-29)
    // - ohp: 50 kg on 2025-01-12 (Sun -> week 2025-01-06)
    let wf = dir.write_file(
        "workouts.csv",
        "\
2025-01-12;squat;5;5;100
2025-01-13;bench;5;5;80
2025-01-10;bench;3;5;170lb
2025-01-06;squat;3;5;225lb
2025-01-05;bench;3;5;80
1970-01-01;deadlift;1;5;140
2025-01-12;ohp;3;5;50
",
    );

    let text = run_with_file(&wf, &["best"], None);
    assert_run(
        &text,
        0,
        "\
bench  80 kg  3x5  2025-01-05  week of 2024-12-30
deadlift  140 kg  1x5  1970-01-01  week of 1969-12-29
ohp  50 kg  3x5  2025-01-12  week of 2025-01-06
squat  225 lb  3x5  2025-01-06  week of 2025-01-06
",
        "",
    );

    let json = run_with_file(&wf, &["best", "--json"], None);
    assert_run(
        &json,
        0,
        "[\
{\"exercise\":\"bench\",\"date\":\"2025-01-05\",\"week\":\"2024-12-30\",\"sets\":3,\"reps\":5,\"weight\":80,\"unit\":\"kg\"},\
{\"exercise\":\"deadlift\",\"date\":\"1970-01-01\",\"week\":\"1969-12-29\",\"sets\":1,\"reps\":5,\"weight\":140,\"unit\":\"kg\"},\
{\"exercise\":\"ohp\",\"date\":\"2025-01-12\",\"week\":\"2025-01-06\",\"sets\":3,\"reps\":5,\"weight\":50,\"unit\":\"kg\"},\
{\"exercise\":\"squat\",\"date\":\"2025-01-06\",\"week\":\"2025-01-06\",\"sets\":3,\"reps\":5,\"weight\":225,\"unit\":\"lb\"}\
]\n",
        "",
    );
}

#[test]
fn best_empty_missing_and_errors() {
    let dir = TestDir::new("best_err");
    let missing = dir.file("missing.csv");

    assert_run(&run_with_file(&missing, &["best"], None), 0, "nothing logged\n", "");
    assert_run(&run_with_file(&missing, &["best", "--json"], None), 0, "[]\n", "");

    assert_run(
        &run_with_file(&missing, &["best", "--bogus"], None),
        2,
        "",
        "unknown argument: --bogus\n",
    );

    // Unreadable file (directory)
    assert_run(
        &run_with_file(dir.path(), &["best"], None),
        1,
        "",
        &format!("cannot read {}\n", dir.path().display()),
    );

    // Wrong field count
    let broken_fields = dir.write_file(
        "broken_fields.csv",
        "2025-01-06;squat;5;5;80\nbad-line\n",
    );
    assert_run(
        &run_with_file(&broken_fields, &["best"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_fields.display()),
    );

    // Unparseable / zero numeric value
    let broken_num = dir.write_file(
        "broken_num.csv",
        "2025-01-06;squat;5;5;80\n2025-01-07;squat;0;5;80\n",
    );
    assert_run(
        &run_with_file(&broken_num, &["best"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_num.display()),
    );
}

// ============================================================================
// import
// ============================================================================

#[test]
fn import_from_file_and_stdin_all_valid() {
    let dir = TestDir::new("import_ok");
    let wf = dir.file("workouts.csv");
    let src = dir.write_file(
        "in.csv",
        "\
date,exercise,sets,weight

2025-01-06,squat,5x5,80kg
2025-01-08,bench-press,3x8,175lb
2024-02-29,deadlift,1x5,140
2000-02-29,ohp,3x5,42.5kg
2025-04-30,row,4x10,60.0
2025-02-28,row,3x10,55kg
",
    );

    let r1 = run_with_file(
        &wf,
        &["import", src.to_str().expect("utf-8 path")],
        None,
    );
    assert_run(&r1, 0, "imported 6, skipped 0\n", "");

    // Import additional rows from stdin ("-"), appending to existing WORKOUT_FILE
    let stdin_csv = "\
date,exercise,sets,weight
2025-01-10,curl,3x12,30lb
";
    let r2 = run_with_file(&wf, &["import", "-"], Some(stdin_csv));
    assert_run(&r2, 0, "imported 1, skipped 0\n", "");

    let saved = fs::read_to_string(&wf).expect("read imported file");
    assert_eq!(
        saved,
        "\
2025-01-06;squat;5;5;80
2025-01-08;bench-press;3;8;175lb
2024-02-29;deadlift;1;5;140
2000-02-29;ohp;3;5;42.5
2025-04-30;row;4;10;60
2025-02-28;row;3;10;55
2025-01-10;curl;3;12;30lb
"
    );
}

#[test]
fn import_partial_writes_valid_rows_and_exits_one() {
    let dir = TestDir::new("import_partial");
    let wf = dir.file("workouts.csv");

    let csv = "\
date,exercise,sets,weight
2025-01-06,squat,5x5,80kg
only,three,fields
2025-1-1,squat,5x5,80kg
1969-12-31,squat,5x5,80kg
2025-01-32,squat,5x5,80kg
2024-02-30,squat,5x5,80kg
2025-02-29,squat,5x5,80kg
2025-04-31,squat,5x5,80kg
2025-01-07,Squat,5x5,80kg
2025-01-07,,5x5,80kg
2025-01-07,squat,5,80kg
2025-01-07,squat,0x5,80kg
2025-01-07,squat,5x100,80kg
2025-01-07,squat,5x5,0kg
2025-01-07,squat,5x5,1000lb
2025-01-07,squat,5x5,heavy
2025-01-08,bench,3x5,175lb
";

    let res = run_with_file(&wf, &["import", "-"], Some(csv));
    assert_run(
        &res,
        1,
        "imported 2, skipped 15\n",
        "\
line 3: needs 4 fields: only,three,fields
line 4: bad date: 2025-1-1
line 5: bad date: 1969-12-31
line 6: bad date: 2025-01-32
line 7: bad date: 2024-02-30
line 8: bad date: 2025-02-29
line 9: bad date: 2025-04-31
line 10: bad exercise: Squat
line 11: bad exercise: 
line 12: bad sets: 5
line 13: bad sets: 0x5
line 14: bad sets: 5x100
line 15: bad weight: 0kg
line 16: bad weight: 1000lb
line 17: bad weight: heavy
",
    );

    // Pin current behavior: valid rows are still written even though exit code is 1.
    let saved = fs::read_to_string(&wf).expect("read partially imported file");
    assert_eq!(
        saved,
        "\
2025-01-06;squat;5;5;80
2025-01-08;bench;3;5;175lb
"
    );
}

#[test]
fn import_arg_and_io_errors() {
    let dir = TestDir::new("import_err");
    let wf = dir.file("workouts.csv");

    assert_run(
        &run_with_file(&wf, &["import"], None),
        2,
        "",
        "import needs a file\n",
    );
    assert_run(
        &run_with_file(&wf, &["import", "--bogus"], None),
        2,
        "",
        "unknown argument: --bogus\n",
    );
    assert_run(
        &run_with_file(&wf, &["import", "a.csv", "b.csv"], None),
        2,
        "",
        "unknown argument: b.csv\n",
    );

    // Missing source file
    let missing_src = dir.file("missing.csv");
    assert_run(
        &run_with_file(
            &wf,
            &["import", missing_src.to_str().expect("utf-8 path")],
            None,
        ),
        1,
        "",
        &format!("cannot read {}\n", missing_src.display()),
    );

    // Unwritable WORKOUT_FILE
    let unwritable = dir.path().join("no-such-dir").join("workouts.csv");
    let res = run_with_file(
        &unwritable,
        &["import", "-"],
        Some("2025-01-06,squat,5x5,80kg\n"),
    );
    assert_run(
        &res,
        1,
        "",
        &format!("cannot write {}\n", unwritable.display()),
    );
}

// ============================================================================
// purge
// ============================================================================

#[test]
fn purge_before_date_border_keeps_exact_day_and_preserves_order_and_units() {
    let dir = TestDir::new("purge_border");
    // Unsorted entries around the border 2025-01-06:
    // - 2025-01-05 (< before) -> purged
    // - 2024-12-31 (< before, lb) -> purged
    // - 2025-01-06 (== before) -> kept! (80.0 also normalized to 80)
    // - 2025-01-07 (> before, lb) -> kept!
    // - 2025-01-06 (== before, kg) -> kept!
    let wf = dir.write_file(
        "workouts.csv",
        "\
2025-01-07;bench;3;8;175lb
2025-01-05;squat;5;5;75
2025-01-06;squat;5;5;80.0
2024-12-31;ohp;3;5;115lb
2025-01-06;row;4;10;65.5
",
    );

    let res = run_with_file(&wf, &["purge", "--before", "2025-01-06"], None);
    assert_run(&res, 0, "purged 2, kept 3\n", "");

    // Kept lines remain in their original file order (purge does not sort)
    let saved = fs::read_to_string(&wf).expect("read purged file");
    assert_eq!(
        saved,
        "\
2025-01-07;bench;3;8;175lb
2025-01-06;squat;5;5;80
2025-01-06;row;4;10;65.5
"
    );

    // Valid leap-year, non-leap Feb 28, and 30-day month boundaries on purge --before
    assert_run(
        &run_with_file(&wf, &["purge", "--before", "2024-02-29"], None),
        0,
        "purged 0, kept 3\n",
        "",
    );
    assert_run(
        &run_with_file(&wf, &["purge", "--before", "2000-02-29"], None),
        0,
        "purged 0, kept 3\n",
        "",
    );
    assert_run(
        &run_with_file(&wf, &["purge", "--before", "2025-02-28"], None),
        0,
        "purged 3, kept 0\n",
        "",
    );
    assert_run(
        &run_with_file(&wf, &["purge", "--before", "2025-04-30"], None),
        0,
        "purged 0, kept 0\n",
        "",
    );
    assert_eq!(fs::read_to_string(&wf).expect("read empty purged file"), "");
}

#[test]
fn purge_missing_file_creates_empty_file() {
    let dir = TestDir::new("purge_missing");
    let wf = dir.file("new.csv");
    assert!(!wf.exists());

    let res = run_with_file(&wf, &["purge", "--before", "2025-01-06"], None);
    assert_run(&res, 0, "purged 0, kept 0\n", "");

    // Pin current behavior: purge creates an empty WORKOUT_FILE even if it did not exist.
    assert!(wf.exists());
    assert_eq!(fs::read_to_string(&wf).expect("read created file"), "");
}

#[test]
fn purge_arg_date_and_file_errors() {
    let dir = TestDir::new("purge_err");
    let wf = dir.file("workouts.csv");

    assert_run(
        &run_with_file(&wf, &["purge", "--before"], None),
        2,
        "",
        "--before needs a value\n",
    );
    assert_run(
        &run_with_file(&wf, &["purge", "--bogus"], None),
        2,
        "",
        "unknown argument: --bogus\n",
    );

    for bad_date in [
        "",
        "2025-1-1",
        "1969-12-31",
        "2100-01-01",
        "2025-00-10",
        "2025-13-10",
        "2025-01-00",
        "2025-01-32",
        "2024-02-30",
        "2025-02-29",
        "2025-04-31",
    ] {
        let res = if bad_date.is_empty() {
            run_with_file(&wf, &["purge"], None)
        } else {
            run_with_file(&wf, &["purge", "--before", bad_date], None)
        };
        assert_run(&res, 2, "", &format!("bad date: {bad_date}\n"));
    }

    // Unreadable file (directory)
    assert_run(
        &run_with_file(dir.path(), &["purge", "--before", "2025-01-06"], None),
        1,
        "",
        &format!("cannot read {}\n", dir.path().display()),
    );

    // Wrong field count
    let broken_fields = dir.write_file(
        "broken_fields.csv",
        "2025-01-06;squat;5;5;80\n2025-01-07;squat\n",
    );
    assert_run(
        &run_with_file(&broken_fields, &["purge", "--before", "2025-01-06"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_fields.display()),
    );

    // Unparseable / zero numeric value
    let broken_num = dir.write_file(
        "broken_num.csv",
        "2025-01-06;squat;5;5;80\n2025-01-07;squat;5;0;80\n",
    );
    assert_run(
        &run_with_file(&broken_num, &["purge", "--before", "2025-01-06"], None),
        1,
        "",
        &format!("{}: line 2 is broken\n", broken_num.display()),
    );

    // Cannot write (nonexistent parent dir: exists() is false so read is skipped, then write fails)
    let unwritable = dir.path().join("no-such-dir").join("workouts.csv");
    assert_run(
        &run_with_file(&unwritable, &["purge", "--before", "2025-01-06"], None),
        1,
        "",
        &format!("cannot write {}\n", unwritable.display()),
    );
}

// ============================================================================
// Data-file reader quirks & end-to-end pin
// ============================================================================

#[test]
fn data_file_quirk_negative_numbers_accepted_by_reader() {
    let dir = TestDir::new("quirk_negative");
    // Reader checks `s == 0 || r == 0 || kg == 0.0`, so negative values are accepted.
    // Even worse, in `best`, `top` starts at `0.0` and `at` starts at `0`, so an exercise
    // whose only entries have negative weights never updates `at` and borrows row 0's data!
    let wf = dir.write_file(
        "workouts.csv",
        "\
2025-01-05;bench;5;5;60
2025-01-06;squat;-5;-3;-80
",
    );

    assert_run(
        &run_with_file(&wf, &["show", "squat"], None),
        0,
        "\
squat
week of 2025-01-06
  2025-01-06  -5x-3  -80 kg
1 sessions
",
        "",
    );
    assert_run(
        &run_with_file(&wf, &["week", "--of", "2025-01-06"], None),
        0,
        "\
week 2025-01-06 to 2025-01-12
  2025-01-06  squat  -5x-3  -80 kg
1 sessions, -1200.0 kg moved
",
        "",
    );
    assert_run(
        &run_with_file(&wf, &["best"], None),
        0,
        "\
bench  60 kg  5x5  2025-01-05  week of 2024-12-30
squat  60 kg  5x5  2025-01-05  week of 2024-12-30
",
        "",
    );
}

#[test]
fn end_to_end_user_workflow() {
    let dir = TestDir::new("e2e");
    let wf = dir.file("workouts.csv");

    assert_run(
        &run_with_file(
            &wf,
            &[
                "log",
                "squat",
                "--sets",
                "5x5",
                "--kg",
                "80",
                "--on",
                "2025-01-06",
            ],
            None,
        ),
        0,
        "logged squat 5x5 80 kg on 2025-01-06\n",
        "",
    );

    assert_run(
        &run_with_file(
            &wf,
            &["import", "-"],
            Some(
                "\
date,exercise,sets,weight
2025-01-05,squat,5x5,75kg
2025-01-12,squat,3x5,220lb
",
            ),
        ),
        0,
        "imported 2, skipped 0\n",
        "",
    );

    assert_run(
        &run_with_file(&wf, &["show", "squat"], None),
        0,
        "\
squat
week of 2024-12-30
  2025-01-05  5x5  75 kg
week of 2025-01-06
  2025-01-06  5x5  80 kg
  2025-01-12  3x5  220 lb
3 sessions
",
        "",
    );

    // 220 lb = 99.7903214 kg > 80 kg
    assert_run(
        &run_with_file(&wf, &["best"], None),
        0,
        "squat  220 lb  3x5  2025-01-12  week of 2025-01-06\n",
        "",
    );

    // BUG PIN: 80*25 + 220*15 = 2000 + 3300 = 5300.0 kg moved (lb not converted!)
    assert_run(
        &run_with_file(&wf, &["week", "--of", "2025-01-06"], None),
        0,
        "\
week 2025-01-06 to 2025-01-12
  2025-01-06  squat  5x5  80 kg
  2025-01-12  squat  3x5  220 lb
2 sessions, 5300.0 kg moved
",
        "",
    );

    assert_run(
        &run_with_file(&wf, &["purge", "--before", "2025-01-06"], None),
        0,
        "purged 1, kept 2\n",
        "",
    );

    assert_run(
        &run_with_file(&wf, &["show", "squat"], None),
        0,
        "\
squat
week of 2025-01-06
  2025-01-06  5x5  80 kg
  2025-01-12  3x5  220 lb
2 sessions
",
        "",
    );
}
