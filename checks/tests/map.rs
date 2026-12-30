use std::fs;
use std::path::Path;

const SOURCE: &str = "\
use std::fs;

fn main() {
    if ready || !ready {
        save();
    }
}

fn save() {
    fs::write(\"log\", \"\");
}
";
const MAP: &str = "\
# Map

| function | lines | called by | writes files |
|---|---|---|---|
| `main` | 3-7 | - | no |
| `save` | 9-11 | main | yes |

| line | code | risk |
|---|---|---|
| 4 | `if ready \\|\\| !ready` | always true |
| 10 | `fs::write` | the result is not read |
";

fn check(name: &str, map: &str, source: &str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("map-{name}"));
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("map.md"), map).expect("map");
    fs::write(root.join("main.rs"), source).expect("source");
    checks::run(&root, &["map", "map.md", "main.rs"])
}

#[test]
fn a_right_map_passes() {
    let text = check("right", MAP, SOURCE);
    assert_eq!(text, Ok("ok 2 functions, 2 risks".to_string()));
}

#[test]
fn every_wrong_map_is_red() {
    for (from, to, says) in [
        (
            "| `save` | 9-11 | main | yes |\n",
            "",
            "not in the map: save",
        ),
        ("9-11", "9-12", "not in the map: save"),
        ("| main | yes", "| - | yes", "not in the map: save"),
        ("| main | yes", "| main | no", "not in the map: save"),
        (
            "| - | no |\n",
            "| - | no |\n| `gone` | 1-2 | - | no |\n",
            "not in the source: gone",
        ),
        ("| 10 |", "| 9 |", "not in that line: 9"),
        (
            "| 10 | `fs::write` | the result is not read |",
            "| 10 |",
            "not in that line: 10",
        ),
        (
            "| 10 | `fs::write` | the result is not read |",
            "| 10 | `fs::write` |",
            "not in that line: 10",
        ),
        ("| always true |", "| |", "not in that line: 4"),
        (
            "ready \\|\\| !ready`",
            "ready \\| !ready`",
            "not in that line: 4",
        ),
        // Bars that are not marked make more cells, so an empty risk cannot hide behind them.
        (
            "ready \\|\\| !ready` | always true |",
            "ready || !ready` ||",
            "not in that line: 4",
        ),
        (
            "ready \\|\\| !ready`",
            "ready || !ready`",
            "not in that line: 4",
        ),
        (
            "# Map\n",
            "|  line | code | risk |\n|---|---|---|\n",
            "two tables",
        ),
        (
            "# Map\n",
            "line | code | risk\n---|---|---\n",
            "without a bar at the left",
        ),
        (
            "# Map\n",
            "line | code | risk\n--- | --- | ---\n",
            "without a bar at the left",
        ),
        (
            "# Map\n",
            "line | code | risk\n---:|---:|---:\n",
            "without a bar at the left",
        ),
        (
            "risk |\n|---|---|---|",
            "risk |\n|---|",
            "no line of dashes below: | line",
        ),
        ("| line |", "| row |", "no function or no risk"),
        (
            "risk |\n|---|---|---|\n",
            "risk |\n",
            "no line of dashes below: | line",
        ),
        ("| 10 |", "\n| 10 |", "no line of dashes below: | 10"),
        (
            "# Map\n",
            "| line | code | risk |\n|---|---|---|\n",
            "two tables",
        ),
        (
            "| 10 |",
            "| 4 | `if ready \\|\\| !ready` | always true |\n| 10 |",
            "twice: | 4",
        ),
    ] {
        let map = MAP.replace(from, to);
        assert!(map != MAP, "{from}");
        let fault = check("wrong", &map, SOURCE).expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    assert!(checks::run(Path::new("nowhere"), &["map", "a", "b"]).is_err());
}

#[test]
fn a_call_and_a_write_are_seen_in_every_form() {
    for (from, to, says) in [
        ("        save();", "        (save());", None),
        (
            "        save();",
            "        unsave();",
            Some("save | 9-11 | - | yes"),
        ),
        (
            "fs::write(\"log\", \"\")",
            "File::create(\"fs::write\")",
            None,
        ),
        (
            "fs::write(\"log\", \"\")",
            "read(\"fs::write\")",
            Some("save | 9-11 | main | no"),
        ),
    ] {
        let seen = check("forms", MAP, &SOURCE.replace(from, to));
        match says {
            None => assert!(seen.is_ok(), "{to}: {seen:?}"),
            Some(row) => assert_eq!(seen, Err(format!("not in the map: {row}"))),
        }
    }
}

#[test]
fn a_function_in_another_form_is_red() {
    for (from, to) in [
        ("fn save()", "pub fn save()"),
        ("fn save()", "fn save<T>()"),
        ("fn save()", "fn\tsave()"),
        ("fn save()", "fn\nsave()"),
        ("fn save()", "fn ()"),
        (
            "fn save() {\n    fs::write(\"log\", \"\");\n}",
            "fn save() {}",
        ),
        ("        save();", "        fn save() {}"),
    ] {
        let source = SOURCE.replace(from, to);
        assert!(source != SOURCE, "{from}");
        let fault = check("other", MAP, &source).expect_err(to);
        assert!(fault.contains("not read here"), "{to}: {fault}");
    }
}

#[test]
fn an_end_inside_a_text_is_red() {
    let texts = [
        "r\"\n}\n{\n\";",
        "r#\"\n}\n{\n\"#;",
        "br#\"\"\n}\n{\n\"\"#;",
        "\"\n}\n{\n\";",
        "/*\n}\n{\n*/",
    ];
    for text in texts {
        let source = SOURCE.replace(
            "        save();",
            &format!("        {text}\n        save();"),
        );
        let fault = check("text", MAP, &source).expect_err(text);
        assert!(fault.contains("a text or a comment"), "{text}: {fault}");
    }
    let fault = check("end", MAP, &format!("{SOURCE}}}\n")).expect_err("an end");
    assert!(fault.contains("an end without a beginning"), "{fault}");
    let more = format!("{SOURCE}\nstruct Row {{\n    kg: f64,\n}}\n");
    assert!(check("struct", MAP, &more).is_ok());
}
