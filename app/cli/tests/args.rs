//! How the words behind a command are read.

use workout::Fault;
use workout::args::Args;

fn read(line: &str) -> Result<Args, Fault> {
    let words: Vec<String> = line.split_whitespace().map(ToString::to_string).collect();
    Args::read(&words, &["name", "--on=", "--json"])
}

#[test]
fn words_are_a_name_values_and_flags() {
    let args = read("--json squat --on 2026-03-02").expect("args");
    assert_eq!(args.name(), "squat");
    assert_eq!(args.value("--on"), "2026-03-02");
    assert!(args.has("--json") && !args.has("--kg"));
    assert_eq!(args.value("--kg"), "");
}

#[test]
fn a_word_that_does_not_fit_is_named() {
    for (line, says) in [
        ("squat row", "unknown argument: row\n"),
        ("--all", "unknown argument: --all\n"),
        ("--on", "--on needs a value\n"),
    ] {
        let fault = read(line).err().expect("a fault");
        assert_eq!((fault.code, fault.text.as_str()), (2, says));
    }
}
