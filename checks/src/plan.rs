//! A plan for a refactoring, as an agent wrote it, held against the code it is about: the old tool
//! in `legacy/` and its tests in `legacy/tests/pins.rs`. One row is one step. Whether the plan is
//! wise is for a reader to say; that it speaks of this code is checked here.

use crate::map::{names, table};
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
fn writes(folder: &Path, file: &str) -> bool {
    let inside = Path::new(file)
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    let new = file == "core/Cargo.toml" || file.starts_with("core/") && file.ends_with(".rs");
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_default();
    let to = real(&folder.join(file)); // a link can lead out of the folder
    let there = to.is_file() && to.starts_with(real(folder));
    inside && (new || there)
}

/// What is wrong with one step.
fn fault(row: &str, known: &Known) -> Option<String> {
    let cells: Vec<&str> = row.split(" | ").collect();
    let [step, what, functions, files, changes, tests] = cells[..] else {
        return Some("not six cells".to_string());
    };
    if step.is_empty() || what.is_empty() {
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
    for step in &steps {
        if let Some(fault) = fault(step, &known) {
            return Err(format!("{fault}, in step {step}"));
        }
    }
    Ok(format!("ok {} steps", steps.len()))
}
