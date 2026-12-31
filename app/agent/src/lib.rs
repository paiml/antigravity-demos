//! A client for the Interactions API and the hosted Antigravity agent.

pub mod answer;
pub mod run;
pub mod store;
pub mod strip;
pub mod tell;
pub mod tools;
pub mod transport;

use answer::Answer;
use run::{LIMITS, Work};
use std::fs;
use std::path::Path;
use store::{Record, Replay};
use transport::{Curl, Transport, URL};

const USAGE: &str = "\
usage:
  workout-agent read <answer.json>
  workout-agent live <request.json> <new folder> [--then <text>]
  workout-agent replay <request.json> <folder> [--then <text>]
  workout-agent strip <folder> <new folder>";

/// What comes from outside: the key, and the path of the training log.
pub struct Outside {
    pub key: String,
    pub log: String,
}

fn read(file: &str) -> Result<String, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    Answer::read(&text).map(|answer| tell::fields(&answer))
}

/// The work on the request in `file`.
fn work<'a>(file: &str, then: &[&'a str], log: &'a str) -> Result<Work<'a>, String> {
    let then = match then {
        [] => None,
        ["--then", text] => Some(*text),
        _ => return Err(USAGE.to_string()),
    };
    Work::new(store::json(Path::new(file))?, then, log)
}

/// A live run. The words, the request and the key are checked before the folder is made.
fn live(work: &Work, dir: &str, key: &str) -> Result<String, String> {
    let mut curl = Curl::new(URL, key)?;
    curl.check(&work.request())?;
    let mut record = Record::new(&mut curl, Path::new(dir))?;
    run::run(work, LIMITS, &mut record)
}

/// Do what the words say. Gives the text to print.
///
/// # Errors
/// Words that are not in `USAGE`, or the reason why the work stopped.
pub fn run(words: &[&str], outside: &Outside) -> Result<String, String> {
    match words {
        ["read", file] => read(file),
        ["strip", from, to] => strip::strip(Path::new(from), Path::new(to)),
        ["live", file, dir, then @ ..] => live(&work(file, then, &outside.log)?, dir, &outside.key),
        ["replay", file, dir, then @ ..] => {
            let mut replay = Replay::new(Path::new(dir));
            let told = run::run(&work(file, then, &outside.log)?, LIMITS, &mut replay)?;
            replay.end().map(|()| told)
        }
        _ => Err(USAGE.to_string()),
    }
}
