//! The calls of a session as files in a folder: `1-request.json`, `1-answer.json`, `2-request.json`
//! and so on. A session writes them, a replay reads them.

use crate::transport::Transport;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// The file `kind` of call `number`.
fn path(dir: &Path, number: u32, kind: &str) -> PathBuf {
    dir.join(format!("{number}-{kind}.json"))
}

fn fault(path: &Path, reason: impl std::fmt::Display) -> String {
    format!("{}: {reason}", path.display())
}

/// Read a JSON file.
///
/// # Errors
/// No such file, or not JSON.
pub fn json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| fault(path, e))?;
    serde_json::from_str(&text).map_err(|e| fault(path, e))
}

/// Write these files, by name and text, to a new folder: all of them, or no folder.
///
/// # Errors
/// The folder is there already, or a file cannot be written.
pub fn folder(dir: &Path, files: &[(String, String)]) -> Result<(), String> {
    fs::create_dir(dir).map_err(|e| fault(dir, e))?;
    let mut files = files.iter();
    let written = files.try_for_each(|(name, text)| fs::write(dir.join(name), text));
    written.map_err(|e| {
        let _ = fs::remove_dir_all(dir); // it is new, so all in it is ours
        fault(dir, e)
    })
}

/// Another transport, and each call of it goes into a new folder.
pub struct Record<'a> {
    by: &'a mut dyn Transport,
    dir: PathBuf,
    number: u32,
}

impl<'a> Record<'a> {
    /// # Errors
    /// The folder is there already: no session is written over another one.
    pub fn new(by: &'a mut dyn Transport, dir: &Path) -> Result<Self, String> {
        fs::create_dir(dir).map_err(|e| fault(dir, e))?;
        let dir = dir.to_path_buf();
        Ok(Self { by, dir, number: 0 })
    }

    fn write(&self, kind: &str, text: &str) -> Result<(), String> {
        let path = path(&self.dir, self.number, kind);
        fs::write(&path, text).map_err(|e| fault(&path, e))
    }
}

impl Transport for Record<'_> {
    fn check(&self, request: &Value) -> Result<(), String> {
        self.by.check(request)
    }

    fn send(&mut self, request: &Value) -> Result<String, String> {
        self.number += 1;
        self.write("request", &format!("{request:#}\n"))?;
        let answer = self.by.send(request)?;
        self.write("answer", &answer)?;
        Ok(answer)
    }
}

/// The answers of an old session. A request that is not the one of that time is an error, so the
/// answer to it would mean nothing.
pub struct Replay {
    dir: PathBuf,
    number: u32,
}

impl Replay {
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        let dir = dir.to_path_buf();
        Self { dir, number: 0 }
    }

    /// # Errors
    /// The session had one more call than the replay.
    pub fn end(&self) -> Result<(), String> {
        let more = path(&self.dir, self.number + 1, "request");
        if more.exists() {
            return Err(fault(&more, "nobody asked for this call"));
        }
        Ok(())
    }
}

impl Transport for Replay {
    fn send(&mut self, request: &Value) -> Result<String, String> {
        self.number += 1;
        let stored = path(&self.dir, self.number, "request");
        if json(&stored)? != *request {
            return Err(fault(
                &stored,
                format!("not what we send now:\n{request:#}"),
            ));
        }
        let answer = path(&self.dir, self.number, "answer");
        fs::read_to_string(&answer).map_err(|e| fault(&answer, e))
    }
}
