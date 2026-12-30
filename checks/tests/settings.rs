//! What `.pmat.yaml` leaves out is this list and no more.

use std::fs;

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
    for other in [".pmat-gates.toml", ".pmatignore", ".paimlignore"] {
        assert!(
            !fs::exists(format!("../{other}")).expect("looks"),
            "{other}"
        );
    }
}
