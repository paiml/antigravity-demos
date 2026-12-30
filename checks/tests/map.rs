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
| 4 | `if ready || !ready` | always true |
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
        ("| line |", "| row |", "no function or no risk"),
    ] {
        let map = MAP.replace(from, to);
        assert!(map != MAP, "{from}");
        let fault = check("wrong", &map, SOURCE).expect_err(to);
        assert!(fault.contains(says), "{to}: {fault}");
    }
    assert!(checks::run(Path::new("nowhere"), &["map", "a", "b"]).is_err());
}
