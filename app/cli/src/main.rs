//! `workout`, a training log. The data file is `$WORKOUT_FILE`, or `workouts.csv` in this folder.

use std::process::ExitCode;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let file = std::env::var("WORKOUT_FILE").unwrap_or_else(|_| "workouts.csv".to_string());
    match workout::run(&words, &file) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(workout::Fault { code, text }) => {
            eprint!("{text}");
            ExitCode::from(code)
        }
    }
}
