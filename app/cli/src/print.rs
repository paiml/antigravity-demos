//! Every line the tool prints, as text and as JSON. No rule of the log is in here.
//!
//! JSON needs no escapes: a name is small letters, digits and `-`, the rest is numbers and dates.

use workout_core::Session;

fn json_work(s: &Session) -> String {
    let (weight, unit) = (s.weight.value(), s.weight.unit());
    format!(
        "\"sets\":{},\"reps\":{},\"weight\":{weight},\"unit\":\"{unit}\"}}",
        s.sets, s.reps
    )
}

fn json_list(sessions: &[&Session], one: impl Fn(&Session) -> String) -> String {
    let all: Vec<_> = sessions.iter().map(|s| one(s) + &json_work(s)).collect();
    format!("[{}]", all.join(","))
}

pub fn history(exercise: &str, sessions: &[&Session]) -> String {
    let mut text = format!("{exercise}\n");
    let mut last = None;
    for s in sessions {
        let monday = s.date.monday();
        if last.replace(monday) != Some(monday) {
            text += &format!("week of {monday}\n");
        }
        text += &format!("  {}  {}x{}  {}\n", s.date, s.sets, s.reps, s.weight);
    }
    text + &format!("{} sessions\n", sessions.len())
}

pub fn history_json(exercise: &str, sessions: &[&Session]) -> String {
    let list = json_list(sessions, |s| {
        format!(
            "{{\"date\":\"{}\",\"week\":\"{}\",",
            s.date,
            s.date.monday()
        )
    });
    format!("{{\"exercise\":\"{exercise}\",\"sessions\":{list}}}\n")
}
