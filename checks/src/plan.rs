//! A plan for a refactoring, as an agent wrote it, held against the code it is about: the old tool
//! in `legacy/` and its tests in `legacy/tests/pins.rs`. One row is one step. Whether the plan is
//! wise is for a reader to say; that it speaks of this code is checked here.

use crate::map::{names, table};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const HEAD: &str = "| step | what | functions | files | changes output | tests |";

/// What a plan may name.
struct Known<'a> {
    folder: &'a Path,
    functions: Vec<&'a str>,
    tests: Vec<&'a str>,
}

/// The names of the tests in `source`: the function right below each `#[test]`.
fn tests(source: &str) -> Vec<&str> {
    let lines = source.lines().zip(source.lines().skip(1));
    let below = lines.filter(|(mark, _)| mark.trim() == "#[test]");
    below
        .filter_map(|(_, line)| line.trim().strip_prefix("fn ")?.split('(').next())
        .collect()
}

/// Whether a step may write `file`: one that is there, or one of the new library in `core/`.
/// A link can lead out of the folder, so the real place counts: that of the file, or of the
/// nearest folder above it that is there.
fn writes(folder: &Path, file: &str) -> bool {
    let path = Path::new(file);
    let inside = path
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    let source = path.starts_with("core") && path.extension().is_some_and(|e| e == "rs");
    let new = source || path == Path::new("core/Cargo.toml");
    let to = folder.join(path);
    let near = to.ancestors().find(|p| p.symlink_metadata().is_ok());
    let real = |path: &Path| fs::canonicalize(path).ok();
    let kept = near.and_then(real).zip(real(folder));
    inside && kept.is_some_and(|(near, all)| near.starts_with(all)) && (new || to.is_file())
}

/// What is wrong with one step.
fn fault(row: &str, known: &Known) -> Option<String> {
    let cells: Vec<&str> = row.split(" | ").collect();
    let [step, what, functions, files, changes, tests] = cells[..] else {
        return Some("not six cells".to_string());
    };
    // One way to write a number, so `01` or `+1` is not another step than `1`.
    let number = step.parse::<u32>().is_ok_and(|n| n.to_string() == step);
    if !number || what.is_empty() {
        return Some("no number or no text".to_string());
    }
    let function = |name: &str| name == "-" || known.functions.contains(&name);
    let file = |name: &str| writes(known.folder, name);
    let test = |name: &str| name == "all" || known.tests.contains(&name);
    let first = |cell: &str, good: &dyn Fn(&str) -> bool, kind: &str| {
        let bad = cell.split(',').map(str::trim).find(|name| !good(name))?;
        Some(format!("no such {kind}: {bad}"))
    };
    first(functions, &function, "function")
        .or_else(|| first(files, &file, "file"))
        .or_else(|| first(tests, &test, "test"))
        .or_else(|| (!["yes", "no"].contains(&changes)).then(|| format!("yes or no: {changes}")))
}

/// Hold the plan in the file `plan` against the code in `folder`.
///
/// # Errors
/// No step, or a step that names a function, file or test that is not there, or no test at all.
pub fn check(root: &Path, plan: &str, folder: &str) -> Result<String, String> {
    let read = |file: &Path| {
        fs::read_to_string(root.join(file)).map_err(|e| format!("{}: {e}", file.display()))
    };
    let plan = read(Path::new(plan))?;
    let source = read(&Path::new(folder).join("legacy/src/main.rs"))?;
    let pins = read(&Path::new(folder).join("legacy/tests/pins.rs"))?;
    let known = Known {
        folder: &root.join(folder),
        functions: names(&source)?,
        tests: tests(&pins),
    };
    let steps = table(&plan, HEAD)?;
    if known.functions.is_empty() || known.tests.is_empty() {
        return Err("no function or no test in the code".to_string());
    }
    if steps.is_empty() {
        return Err("no step".to_string());
    }
    let mut numbers = BTreeSet::new();
    for step in &steps {
        if !numbers.insert(step.split(" | ").next()) {
            return Err(format!("a number twice, in step {step}"));
        }
        if let Some(fault) = fault(step, &known) {
            return Err(format!("{fault}, in step {step}"));
        }
    }
    Ok(format!("ok {} steps", steps.len()))
}
