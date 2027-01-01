//! A source receipt for every demo: which commit it is, and that this commit passed its checks.
//!
//! Nobody tells this check that the others passed. It runs them, in a new clone of the commit. What
//! lies beside the commit on this disk, built, hidden or changed, is not in the clone.

use crate::demos;
use crate::shell::Runner;
use serde::Serialize;
use std::fs;
use std::path::Path;

/// The checks that a receipt speaks for. Each is a target of the Makefile.
const TARGETS: [&str; 4] = ["comply", "contracts", "coverage", "demos"];

/// What the recorder of a demo reads. `coverage_pct` is the floor of `make coverage`.
#[derive(Serialize)]
struct Receipt<'a> {
    schema_version: u32,
    repo: &'a str,
    demo: &'a str,
    commit: &'a str,
    tree_sha: &'a str,
    workflow_ref: &'a str,
    pmat_comply: &'a str,
    coverage_pct: f64,
    pv_contracts: &'a str,
    commands_out_sha256: &'a str,
}

/// The name of a receipt and its text.
type Paper = (String, String);

/// What a command prints, when it ends well.
fn said(dir: &Path, words: &[&str], run: Runner) -> Result<String, String> {
    let ran = run(dir, words)?;
    if ran.code == 0 {
        Ok(ran.text)
    } else {
        Err(format!("{}\n{}", words.join(" "), ran.text))
    }
}

/// The commit and its tree.
fn ids(dir: &Path, run: Runner) -> Result<String, String> {
    said(dir, &["git", "rev-parse", "HEAD", "HEAD^{tree}"], run)
}

/// The sha256 of one `commands.out`. Git calls a file unchanged when only its
/// line ends differ, so its bytes are held against the commit here.
fn sum(copy: &Path, file: &str, run: Runner) -> Result<String, String> {
    let entry = said(copy, &["git", "ls-tree", "HEAD", "--", file], run)?;
    let blob = said(copy, &["git", "hash-object", "--no-filters", file], run)?;
    if entry != format!("100644 blob {}\t{file}\n", blob.trim_end()) {
        return Err(format!("{file}: not the file of the commit"));
    }
    let line = said(copy, &["sha256sum", file], run)?;
    Ok(line.split(' ').next().unwrap_or_default().to_string())
}

/// Whether `name` can be the workflow that runs this: `owner/repo/path@ref`.
fn is_workflow(name: &str) -> bool {
    let sign = |c: char| c.is_ascii_alphanumeric() || "._/@:+-".contains(c);
    let (path, at) = name.split_once('@').unwrap_or_default();
    let parts: Vec<&str> = path.split('/').collect();
    !at.is_empty() && parts.len() > 2 && !parts.contains(&"") && name.chars().all(sign)
}

/// Run the checks in `copy`, then write down every demo. A check may leave files that git ignores,
/// but no other, and no other commit.
fn papers(copy: &Path, ids_of: &str, workflow: &str, run: Runner) -> Result<Vec<Paper>, String> {
    for target in TARGETS {
        said(copy, &["make", target], run)?;
    }
    let changed = said(copy, &["git", "status", "--porcelain"], run)?;
    if !changed.is_empty() || ids(copy, run)? != ids_of {
        return Err(format!("the checks changed the commit:\n{changed}"));
    }
    let (commit, tree_sha) = ids_of.trim_end().split_once('\n').unwrap_or_default();
    let mut papers = Vec::new();
    for (dir, demo) in demos::all(copy)? {
        let receipt = Receipt {
            schema_version: 1,
            repo: "antigravity-demos",
            demo: &demo,
            commit,
            tree_sha,
            workflow_ref: workflow,
            pmat_comply: "pass",
            coverage_pct: 100.0,
            pv_contracts: "pass",
            commands_out_sha256: &sum(copy, &format!("{dir}/commands.out"), run)?,
        };
        let text = serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?;
        papers.push((format!("{demo}.source-receipt.json"), text));
    }
    Ok(papers)
}

/// Run the checks on the commit, then write `receipts/<demo>.source-receipt.json` for every demo.
///
/// # Errors
/// A folder `receipts` that is there already, a check that is red or changes the commit, or a
/// `commands.out` that is not the one of the commit. Then there is no receipt at all.
pub fn write(root: &Path, workflow: &str, run: Runner) -> Result<String, String> {
    if !is_workflow(workflow) {
        return Err(format!("not a workflow: {workflow:?}"));
    }
    let to = root.join("receipts");
    if to.symlink_metadata().is_ok() {
        return Err("receipts: there already".to_string());
    }
    let ids_of = ids(root, run)?;
    let made = said(root, &["mktemp", "-d"], run)?;
    let copy = Path::new(made.trim_end());
    let clone = ["git", "clone", "-q", "--no-local", ".", made.trim_end()];
    let papers = said(root, &clone, run).and_then(|_| papers(copy, &ids_of, workflow, run));
    let _ = fs::remove_dir_all(copy); // `mktemp` made it, some lines above
    let papers = papers?;
    fs::create_dir(&to).map_err(|e| format!("receipts: {e}"))?;
    let put = |(name, text): &Paper| fs::write(to.join(name), format!("{text}\n"));
    let all = papers.iter().try_for_each(put);
    let all = all.inspect_err(|_| drop(fs::remove_dir_all(&to))); // made here, two lines above
    all.map_err(|e| format!("receipts: {e}"))?;
    let commit = ids_of.lines().next().unwrap_or_default();
    Ok(format!("ok {} receipts for {commit}", papers.len()))
}
