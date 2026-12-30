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
/// A function in another form is an error, so none is left out without a word.
fn functions(source: &str) -> Result<Vec<Function<'_>>, String> {
    let mut found: Vec<Function> = Vec::new();
    let mut inside = false;
    for (i, line) in source.lines().enumerate() {
        let name = line.strip_prefix("fn ").and_then(|l| l.split('(').next());
        let whole = name.is_some_and(|n| n.chars().all(is_name)) && !line.ends_with('}');
        if format!(" {}", line.trim_start()).contains(" fn ") && (inside || !whole) {
            return Err(format!("line {}: a function that is not read here", i + 1));
        }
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
    Ok(found)
}

/// The names of the functions in a file.
pub(crate) fn names(source: &str) -> Result<Vec<&str>, String> {
    Ok(functions(source)?.iter().map(|f| f.name).collect())
}

/// What the name of a function is made of.
fn is_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Whether `line` calls `name`: the whole name, with a bracket behind it.
fn calls(line: &str, name: &str) -> bool {
    let whole = |at: usize| !line[..at].ends_with(is_name);
    line.match_indices(&format!("{name}("))
        .any(|(at, _)| whole(at))
}

/// What changes files, in the words of the standard library.
const WRITES: [&str; 6] = [
    "fs::write(",
    "fs::remove_",
    "fs::rename(",
    "fs::copy(",
    "File::create",
    "OpenOptions",
];

/// The row that is right for `function`.
fn row(function: &Function, all: &[Function]) -> String {
    let caller = |f: &&Function| f.body.iter().skip(1).any(|l| calls(l, function.name));
    let mut callers: Vec<&str> = all.iter().filter(caller).map(|f| f.name).collect();
    if callers.is_empty() {
        callers.push("-");
    }
    let callers = callers.join(", ");
    let changes = |l: &&str| WRITES.iter().any(|w| l.contains(w));
    let writes = ["no", "yes"][usize::from(function.body.iter().any(changes))];
    let last = function.first + function.body.len() - 1;
    format!(
        "{} | {}-{last} | {callers} | {writes}",
        function.name, function.first
    )
}

/// One row, without the outer bars and the marks for code.
fn plain(row: &str) -> String {
    let cells = row.trim_matches('|').replace('`', "");
    let cells: Vec<&str> = cells.split('|').map(str::trim).collect();
    cells.join(" | ")
}

/// The rows of a table, if a line of dashes stands below its head.
fn below<'a, 'b>(block: &'b [&'a str]) -> Option<&'b [&'a str]> {
    let (line, rows) = block.get(1..)?.split_first()?;
    let dashes = line.contains("--") && line.chars().all(|c| "|-: ".contains(c));
    dashes.then_some(rows)
}

/// The rows under the table head `head`, or none if there is no such table.
///
/// Every table in the text needs a head with a line of dashes below it, so a row that stands
/// alone is an error. So is a second table with this head, or the same row twice.
pub(crate) fn table(text: &str, head: &str) -> Result<BTreeSet<String>, String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut found = Vec::new();
    for block in lines.split(|l| !l.starts_with('|')) {
        let Some(first) = block.first() else {
            continue;
        };
        let rows = below(block).ok_or_else(|| format!("no line of dashes below: {first}"))?;
        if *first == head {
            found.push(rows);
        }
    }
    if found.len() > 1 {
        return Err(format!("two tables: {head}"));
    }
    let mut rows = BTreeSet::new();
    match found.concat().iter().find(|r| !rows.insert(plain(r))) {
        Some(row) => Err(format!("twice: {row}")),
        None => Ok(rows),
    }
}

/// Whether the code of a risk stands in the line it names, and the risk is told.
fn stands(risk: &str, source: &str) -> bool {
    let bare = |text: &str| {
        let text = text.replace("\\|", "|"); // a bar in a table can be written so
        text.split_whitespace().collect::<String>()
    };
    let Some((line, rest)) = risk.split_once(" | ") else {
        return false;
    };
    let Some((code, told)) = rest.rsplit_once(" | ") else {
        return false;
    };
    let line = line
        .parse::<usize>()
        .ok()
        .and_then(|n| source.lines().nth(n.checked_sub(1)?));
    let full = !bare(code).is_empty() && !told.is_empty();
    full && line.is_some_and(|l| bare(l).contains(&bare(code)))
}

/// Hold the map in the file `map` against the file `source`.
///
/// # Errors
/// A function that is missing, wrong or invented, no risk, or a risk whose code is not in its line.
pub fn check(root: &Path, map: &str, source: &str) -> Result<String, String> {
    let read = |file: &str| fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"));
    let (map, source) = (read(map)?, read(source)?);
    let all = functions(&source)?;
    let right: BTreeSet<String> = all.iter().map(|f| row(f, &all)).collect();
    let said = table(&map, "| function | lines | called by | writes files |")?;
    for (rows, others, wrong) in [(&right, &said, "map"), (&said, &right, "source")] {
        if let Some(row) = rows.difference(others).next() {
            return Err(format!("not in the {wrong}: {row}"));
        }
    }
    let risks = table(&map, "| line | code | risk |")?;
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
