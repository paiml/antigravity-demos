//! A map of a source file, as an agent wrote it, held against the file itself.
//! One table names every function: `| function | lines | called by | writes files |`. The other
//! names risks: `| line | code | risk |`. The code must stand in that line; the risk is an opinion.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// One function, from its first line to the `}` that ends it. Lines count from 1.
struct Function<'a> {
    name: &'a str,
    first: usize,
    body: Vec<&'a str>,
}

/// The functions of a file in the layout of rustfmt: they begin and end at the left border.
fn functions(source: &str) -> Vec<Function<'_>> {
    let mut found: Vec<Function> = Vec::new();
    let mut inside = false;
    for (i, line) in source.lines().enumerate() {
        let name = line.strip_prefix("fn ").and_then(|l| l.split('(').next());
        if let Some(name) = name {
            inside = true;
            let body = Vec::new();
            found.push(Function {
                name,
                first: i + 1,
                body,
            });
        }
        if let (true, Some(function)) = (inside, found.last_mut()) {
            function.body.push(line);
            inside = line != "}";
        }
    }
    found
}

/// The names of the functions in a file.
pub(crate) fn names(source: &str) -> Vec<&str> {
    functions(source).iter().map(|f| f.name).collect()
}

/// The row that is right for `function`.
fn row(function: &Function, all: &[Function]) -> String {
    let call = format!(" {}(", function.name);
    let calls = |f: &&Function| f.body.iter().skip(1).any(|l| l.contains(&call));
    let mut callers: Vec<&str> = all.iter().filter(calls).map(|f| f.name).collect();
    if callers.is_empty() {
        callers.push("-");
    }
    let callers = callers.join(", ");
    let writes = ["no", "yes"][usize::from(function.body.iter().any(|l| l.contains("fs::write(")))];
    let last = function.first + function.body.len() - 1;
    format!(
        "{} | {}-{last} | {callers} | {writes}",
        function.name, function.first
    )
}

/// The rows under the table head `head`, without the outer bars and the marks for code.
pub(crate) fn table(map: &str, head: &str) -> BTreeSet<String> {
    let rows = map
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != head)
        .skip(2);
    let plain = |l: &str| {
        let cells = l.trim_matches('|').replace('`', "");
        cells
            .split('|')
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(" | ")
    };
    rows.take_while(|l| l.starts_with('|')).map(plain).collect()
}

/// Whether the code of a risk stands in the line it names.
fn stands(risk: &str, source: &str) -> bool {
    let plain = |text: &str| {
        text.replace('|', " ")
            .split_whitespace()
            .collect::<String>()
    };
    let Some((line, rest)) = risk.split_once(" | ") else {
        return false;
    };
    let Some((code, _)) = rest.rsplit_once(" | ") else {
        return false;
    };
    let line = line
        .parse::<usize>()
        .ok()
        .and_then(|n| source.lines().nth(n.checked_sub(1)?));
    !plain(code).is_empty() && line.is_some_and(|l| plain(l).contains(&plain(code)))
}

/// Hold the map in the file `map` against the file `source`.
///
/// # Errors
/// A function that is missing, wrong or invented, no risk, or a risk whose code is not in its line.
pub fn check(root: &Path, map: &str, source: &str) -> Result<String, String> {
    let read = |file: &str| fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"));
    let (map, source) = (read(map)?, read(source)?);
    let all = functions(&source);
    let right: BTreeSet<String> = all.iter().map(|f| row(f, &all)).collect();
    let said = table(&map, "| function | lines | called by | writes files |");
    for (rows, others, wrong) in [(&right, &said, "map"), (&said, &right, "source")] {
        if let Some(row) = rows.difference(others).next() {
            return Err(format!("not in the {wrong}: {row}"));
        }
    }
    let risks = table(&map, "| line | code | risk |");
    if let Some(risk) = risks.iter().find(|r| !stands(r, &source)) {
        return Err(format!("not in that line: {risk}"));
    }
    if right.is_empty() || risks.is_empty() {
        return Err("no function or no risk".to_string());
    }
    Ok(format!(
        "ok {} functions, {} risks",
        right.len(),
        risks.len()
    ))
}
