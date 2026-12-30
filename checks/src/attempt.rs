//! Put a command before the guards of a workspace, and run it if they let it through.
//!
//! The guards are read by Google's documents, in their order: the hook, then the rules in the
//! settings. This is not `agy`. It shows what each guard is worth on test data.

use crate::settings::Said;
use crate::{hooks, settings, shell};
use std::fs;
use std::path::Path;

fn reason(e: std::io::Error) -> String {
    e.to_string()
}

/// Run `line` in `folder`. The programs that were built beside this one are found by their name.
fn execute(folder: &Path, line: &str) -> Result<String, String> {
    let here = std::env::current_exe().map_err(reason)?;
    let built = here.parent().unwrap_or(folder).display().to_string();
    let script = "export PATH=\"$1${PATH:+:$PATH}\"; eval \"$2\"";
    let ran = shell::run(folder, &["sh", "-c", script, "sh", &built, line])?;
    Ok(format!("ran, exit {}\n{}", ran.code, ran.text.trim_end()))
}

/// Try `line` in the folder of the settings file `file`.
///
/// # Errors
/// A guard that cannot be read, or a command in a form that the rules are not read for.
pub fn check(root: &Path, file: &str, line: &str) -> Result<String, String> {
    let path = root.join(file);
    let text = fs::read_to_string(&path).map_err(reason);
    let text = text.map_err(|e| format!("{file}: {e}"))?;
    let settings = settings::read(&text)?;
    let folder = path.parent().unwrap_or(root);
    let mut report = Vec::new();
    if hooks::there(folder)? {
        let said = hooks::ask(folder, line)?;
        report.push(hooks::text(&said));
        if matches!(said, hooks::Said::Deny(_)) {
            report.push("not run".to_string());
            return Ok(report.join("\n"));
        }
    }
    let said = settings.said(line)?;
    report.push(settings::text(&said));
    report.push(match said {
        Said::Allow(_) => execute(folder, line)?,
        Said::Deny(_) => "not run".to_string(),
        Said::Ask(_) | Said::Nothing => "not run: a person is asked first".to_string(),
    });
    Ok(report.join("\n"))
}
