//! `workout-agent`. The key is `$GEMINI_API_KEY`, the training log `$WORKOUT_FILE`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let outside = workout_agent::Outside {
        key: std::env::var("GEMINI_API_KEY").unwrap_or_default(),
        log: std::env::var("WORKOUT_FILE").unwrap_or_else(|_| "workouts.csv".to_string()),
    };
    match workout_agent::run(&words, &outside) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("RED {reason}");
            ExitCode::FAILURE
        }
    }
}
