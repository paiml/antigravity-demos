use checks::falsifiers::read;

/// One entry in the only form that is allowed.
const ENTRY: &str = "  - id: A-1\n    rule: a rule\n    prediction: it is red\n    test: cargo test -p x --test y z -- --exact\n    if_fails: too bad\n";
const TEST: &str = "cargo test -p x --test y z -- --exact";

/// What may stand above the list: a quote, a list and items.
const HEAD: &str = "equations:\n  a: 'b = c'\n  d: [e (1), f]\n  g:\n    - h i\n";

/// A contract with `entries` in its list.
fn contract(entries: &str) -> String {
    format!("{HEAD}falsification_tests:\n{entries}qa_gate:\n  id: F\n")
}

#[track_caller]
fn red(yaml: &str, says: &str) {
    let fault = read(yaml).expect_err(yaml);
    assert!(fault.contains(says), "{yaml}\n{fault}");
}

#[test]
fn every_entry_is_read() {
    let yaml = contract(&ENTRY.repeat(3));
    assert_eq!(read(&yaml), Ok(vec![["x", "y", "z"]; 3]));
}

#[test]
fn every_other_form_is_red() {
    // Each of these is YAML, and could hide an entry or run over the lines that follow.
    for line in [
        "",
        "# x",
        "  # x",
        "---",
        "...",
        "a: |",
        "a: >",
        "a: \"b",
        "a: 'b",
        "a: 'b' 'c",
        "a: {b",
        "a: [b",
        "a: [b #]",
        "a: [b, 'c]",
        "a: [b, [c]",
        "a: &b c",
        "a: *b",
        "a: !b c",
        "a:  'b",
        "? a",
        "- 'a",
        "- - a",
        "\"a\": b",
        "a: \\",
        "a:\r",
        "a:\tb",
        "a: b\u{85}",
        "a: b\u{2028}",
    ] {
        red(&format!("{line}\n{}", contract(ENTRY)), "not a plain line");
        red(
            &contract(&format!("{ENTRY}{line}\n{ENTRY}")),
            "not a plain line",
        );
    }
    for extra in ["  - test: x\n", "x\n"] {
        red(
            &contract(&format!("{ENTRY}{extra}{ENTRY}")),
            "wanted `  - id: `",
        );
    }
    for (from, to) in [("test: c", "test:\n      c"), (TEST, "'q'"), (TEST, "[q]")] {
        red(&contract(&ENTRY.replace(from, to)), "wanted `    test: `");
    }
    red(
        &contract(ENTRY).replace("qa_gate", "other"),
        "wanted `  - id: `",
    );
    red(
        &format!("falsification_tests:\n{ENTRY}"),
        "wanted `  - id: `",
    );
    red(&contract(""), "names no test");
    red("equations:\n", "not one list");
    red(&contract(ENTRY).repeat(2), "not one list");
}

#[test]
fn every_other_command_is_red() {
    for test in [
        "cargo test -- --exact",
        "cargo test -p x --test y -- --exact",
        "cargo test -p x --test y --no-run -- --exact",
        "cargo test -p x --test y z;true -- --exact",
        "nonexistent",
    ] {
        let other = ENTRY.replace(TEST, test);
        red(
            &contract(&format!("{ENTRY}{other}")),
            "not one exact cargo test",
        );
    }
}
