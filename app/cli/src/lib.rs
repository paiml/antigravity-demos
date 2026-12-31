//! The commands: read the words and the data file, ask `workout-core`, print the answer.

pub mod args;
mod mcp;
mod print;

use args::Args;
use std::fs;
use std::io::ErrorKind;
use workout_core::{Date, Log, Session, Unit, Weight, exercise, sets};

const USAGE: &str = "\
usage:
  workout log <exercise> --sets 5x5 --kg 80 --on <date>
  workout log <exercise> --sets 5x5 --lb 175 --on <date>
  workout show <exercise> [--json]
  workout week --of <date> [--json]
  workout best [--json]
  workout import <file.csv or ->
  workout purge --before <date>
  workout mcp
";

/// Why a command did not work. Code 1 is a problem with the data, code 2 with the command line.
#[derive(Debug, PartialEq)]
pub struct Fault {
    pub code: u8,
    pub text: String,
}

impl Fault {
    fn usage(text: impl Into<String>) -> Self {
        Self {
            code: 2,
            text: text.into() + "\n",
        }
    }

    fn data(text: impl Into<String>) -> Self {
        Self {
            code: 1,
            text: text.into() + "\n",
        }
    }
}

type Answer = Result<String, Fault>;

/// A command gets the words behind its name, and the data file.
type Command = fn(&[String], &str) -> Answer;

const COMMANDS: &[(&str, Command)] = &[
    ("log", log),
    ("show", show),
    ("week", week),
    ("best", best),
    ("import", import),
    ("purge", purge),
    ("mcp", mcp),
];

/// Run one command on the data file. Gives the text to print.
///
/// # Errors
/// A `Fault`, with the exit code and the reason.
pub fn run(words: &[String], file: &str) -> Answer {
    let known = |word: &String| COMMANDS.iter().find(|(name, _)| name == word);
    let usage = Fault {
        code: 2,
        text: USAGE.to_string(),
    };
    let (_, command) = words.first().and_then(known).ok_or(usage)?;
    command(&words[1..], file)
}

/// The log in the data file, or nothing if there is no such file.
fn read_log(file: &str) -> Result<Option<Log>, Fault> {
    match fs::read_to_string(file) {
        Ok(text) => Log::parse(&text)
            .map(Some)
            .map_err(|e| Fault::data(format!("{file}: {e}"))),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Fault::data(format!("cannot read {file}"))),
    }
}

/// How the log is read, when it matters whether the file is there.
type Load = fn(&str) -> Result<Log, Fault>;

/// The log of the command line: a file that is not there yet is an empty log.
fn load(file: &str) -> Result<Log, Fault> {
    read_log(file).map(Option::unwrap_or_default)
}

fn save(log: &Log, file: &str) -> Result<(), Fault> {
    fs::write(file, log.to_string()).map_err(|_| Fault::data(format!("cannot write {file}")))
}

/// The new session, with the first thing that is wrong with it.
fn session(args: &Args) -> Result<Session, String> {
    let exercise = exercise(args.name())?;
    let (sets, reps) = sets(args.value("--sets"))?;
    let weight = match (args.has("--kg"), args.has("--lb")) {
        (true, false) => Weight::new(args.value("--kg"), Unit::Kg),
        (false, true) => Weight::new(args.value("--lb"), Unit::Lb),
        _ => Err("give --kg or --lb".to_string()),
    }?;
    let date = args.value("--on").parse()?;
    Ok(Session {
        date,
        exercise,
        sets,
        reps,
        weight,
    })
}

fn log(words: &[String], file: &str) -> Answer {
    let args = Args::read(words, &["name", "--sets=", "--kg=", "--lb=", "--on="])?;
    let session = session(&args).map_err(Fault::usage)?;
    let Session {
        date,
        exercise,
        sets,
        reps,
        weight,
    } = &session;
    let answer = format!("logged {exercise} {sets}x{reps} {weight} on {date}\n");
    let mut log = load(file)?;
    log.add(session);
    save(&log, file)?;
    Ok(answer)
}

fn show(words: &[String], file: &str) -> Answer {
    let args = Args::read(words, &["name", "--json"])?;
    history(args.name(), args.has("--json"), file, load)
}

/// The sessions of one exercise. The command line and the server for agents both ask here.
fn history(name: &str, as_json: bool, file: &str, load: Load) -> Answer {
    let name = exercise(name).map_err(Fault::usage)?;
    let log = load(file)?;
    let print = if as_json {
        print::history_json
    } else {
        print::history
    };
    Ok(print(&name, &log.history(&name)))
}

fn week(words: &[String], file: &str) -> Answer {
    let args = Args::read(words, &["--of=", "--json"])?;
    let date = args.value("--of").parse().map_err(Fault::usage)?;
    let log = load(file)?;
    let print = if args.has("--json") {
        print::week_json
    } else {
        print::week
    };
    Ok(print(&log.week(date)))
}

fn best(words: &[String], file: &str) -> Answer {
    let args = Args::read(words, &["--json"])?;
    let log = load(file)?;
    let print = if args.has("--json") {
        print::best_json
    } else {
        print::best
    };
    Ok(print(&log.best()))
}

/// The text of a file, or of standard input when the name is `-`.
fn read_input(name: &str) -> std::io::Result<String> {
    if name == "-" {
        return std::io::read_to_string(std::io::stdin());
    }
    fs::read_to_string(name)
}

fn import(words: &[String], file: &str) -> Answer {
    let args = Args::read(words, &["name"])?;
    if args.name().is_empty() {
        return Err(Fault::usage("import needs a file"));
    }
    let text =
        read_input(args.name()).map_err(|_| Fault::data(format!("cannot read {}", args.name())))?;
    let mut log = load(file)?;
    let result = log.import(&text);
    save(&log, file)?;
    let summary = format!("imported {}, skipped {}", result.added, result.faults.len());
    if result.faults.is_empty() {
        return Ok(summary + "\n");
    }
    Err(Fault::data(format!(
        "{summary}\n{}",
        result.faults.join("\n")
    )))
}

fn purge(words: &[String], file: &str) -> Answer {
    let args = Args::read(words, &["--before="])?;
    purge_before(args.value("--before"), file, load)
}

/// Delete what is older than this date. The command line and the server for agents both ask here.
/// A file with nothing to delete is not written.
fn purge_before(date: &str, file: &str, load: Load) -> Answer {
    let date: Date = date.parse().map_err(Fault::usage)?;
    let mut log = load(file)?;
    let (purged, kept) = log.purge(date);
    if purged > 0 {
        save(&log, file)?;
    }
    Ok(format!("purged {purged}, kept {kept}\n"))
}

/// Serve an agent until its input ends. Every answer is printed by the server itself.
fn mcp(words: &[String], file: &str) -> Answer {
    Args::read(words, &[])?;
    let (input, output) = (std::io::stdin().lock(), std::io::stdout());
    let served = mcp::server(file).serve(input, output);
    served.map_err(|e| Fault::data(e.to_string()))?;
    Ok(String::new())
}
