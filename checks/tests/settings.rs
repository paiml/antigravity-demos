//! What `.pmat.yaml` leaves out is this list and no more.

use std::fs;
use std::process::Command;

#[test]
fn one_file_and_three_checks_are_left_out() {
    let text = fs::read_to_string("../.pmat.yaml").expect("settings");
    let lines = text.lines().map(str::trim);
    let settings: Vec<&str> = lines.filter(|l| !l.starts_with('#')).collect();
    assert_eq!(
        settings,
        [
            "comply:",
            "thresholds:",
            "min_verification_level: L3",
            "tdg_exclude_paths: [\"legacy/src/main.rs\"]",
            "checks:",
            "cb-1700:",
            "enabled: false",
            "cb-1701:",
            "enabled: false",
            "cb-1703:",
            "enabled: false",
        ]
    );
}

/// A tracked file that can also tell pmat what to leave out, wherever it lies.
fn tells_pmat(path: &str) -> bool {
    let name = path.to_lowercase();
    name.contains("pmat") || name.ends_with("ignore") && !name.ends_with(".gitignore")
}

#[test]
fn no_other_file_leaves_anything_out() {
    let list = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir("..")
        .output()
        .expect("git");
    let list = String::from_utf8(list.stdout).expect("names");
    let files: Vec<&str> = list.split_terminator('\0').collect();
    let found: Vec<&&str> = files.iter().filter(|f| tells_pmat(f)).collect();
    assert_eq!(found, [&".pmat.yaml"]);
    // The path that is left out fits any folder with this ending.
    let left_out = files.iter().filter(|f| f.ends_with("legacy/src/main.rs"));
    assert!(left_out.count() <= 1);
    for other in [
        ".pmat.yml",
        "a/pmat.toml",
        ".pmat/config.toml",
        ".pmatignore",
        "a/.paimlignore",
    ] {
        assert!(tells_pmat(other), "{other}");
    }
    assert!(!tells_pmat("app/.gitignore"));
}
