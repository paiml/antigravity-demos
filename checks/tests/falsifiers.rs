use checks::falsifiers::read;

/// One entry in the only form that is allowed.
const ENTRY: &str = "  - id: A-1\n    rule: a rule\n    prediction: it is red\n    test: cargo test -p x --test y z -- --exact\n    if_fails: too bad\n";

/// A contract with `entries` in its list.
fn contract(entries: &str) -> String {
    format!("equations:\n  a: b\nfalsification_tests:\n{entries}qa_gate:\n  id: F\n")
}

#[test]
fn every_entry_is_read() {
    let yaml = contract(&ENTRY.repeat(3));
    let words: Vec<&str> = "cargo test -p x --test y z -- --exact".split(' ').collect();
    assert_eq!(read(&yaml), Ok(vec![words; 3]));
}

#[test]
fn every_other_form_is_red() {
    let red = |yaml: &str, says: &str| {
        let fault = read(yaml).expect_err(yaml);
        assert!(fault.contains(says), "{yaml}\n{fault}");
    };
    // Between two entries, or in place of one: each of these is YAML, and could hide an entry.
    for extra in [
        "\n",
        "# x\n",
        "  # x\n",
        "  - test: x\n",
        "  - { test: x }\n",
        "    tags:\n",
    ] {
        red(
            &contract(&format!("{ENTRY}{extra}{ENTRY}")),
            "wanted `  - id: `",
        );
    }
    // In place of a value: a block, a quote or an anchor can run over the lines that follow.
    for value in ["|", ">", "\"a", "'a", "{ a", "[a", "&a b", "*a", "!a b", ""] {
        red(
            &contract(&ENTRY.replace("a rule", value)),
            "wanted `    rule: `",
        );
    }
    for (from, to) in [
        ("    test: ", "    test:\n      "),
        ("test: c", "\"test\": c"),
    ] {
        red(&contract(&ENTRY.replace(from, to)), "wanted `    test: `");
    }
    for test in [
        "cargo test -- --exact",
        "cargo test -p x --test y -- --exact",
        "cargo test -p x --test y --no-run -- --exact",
        "cargo test -p x --test y z;true -- --exact",
        "nonexistent",
    ] {
        let other = ENTRY.replace("cargo test -p x --test y z -- --exact", test);
        red(
            &contract(&format!("{ENTRY}{other}")),
            "not one exact cargo test",
        );
    }
    for hidden in ['\\', '\r', '\t', '\u{85}', '\u{2028}'] {
        red(
            &contract(&ENTRY.replace("a rule", &format!("a{hidden}rule"))),
            "not plain text",
        );
    }
    red(&contract(""), "names no test");
    red("equations:\n", "not one list");
    red(&contract(ENTRY).repeat(2), "not one list");
    red(
        &contract(ENTRY).replace("qa_gate:", "other:"),
        "wanted `  - id: `",
    );
    red(
        &format!("falsification_tests:\n{ENTRY}"),
        "wanted `  - id: `",
    );
}
