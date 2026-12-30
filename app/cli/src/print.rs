//! Every line the tool prints, as text and as JSON. No rule of the log is in here.
//!
//! JSON needs no escapes: a name is small letters, digits and `-`, the rest is numbers and dates.

use workout_core::{Session, Week};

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

pub fn week(week: &Week) -> String {
    let mut text = format!("week {} to {}\n", week.from, week.to);
    for s in &week.sessions {
        let Session {
            date,
            exercise,
            sets,
            reps,
            weight,
        } = s;
        text += &format!("  {date}  {exercise}  {sets}x{reps}  {weight}\n");
    }
    let count = week.sessions.len();
    text + &format!("{count} sessions, {:.1} kg moved\n", week.total_kg)
}

pub fn week_json(week: &Week) -> String {
    let list = json_list(&week.sessions, |s| {
        format!("{{\"date\":\"{}\",\"exercise\":\"{}\",", s.date, s.exercise)
    });
    let (from, to, count) = (week.from, week.to, week.sessions.len());
    let total = week.total_kg;
    format!(
        "{{\"from\":\"{from}\",\"to\":\"{to}\",\"sessions\":{list},\"count\":{count},\"total_kg\":{total:.1}}}\n"
    )
}

pub fn best(sessions: &[&Session]) -> String {
    if sessions.is_empty() {
        return "nothing logged\n".to_string();
    }
    let line = |s: &&Session| {
        let Session {
            date,
            exercise,
            sets,
            reps,
            weight,
        } = s;
        format!(
            "{exercise}  {weight}  {sets}x{reps}  {date}  week of {}\n",
            date.monday()
        )
    };
    sessions.iter().map(line).collect()
}

pub fn best_json(sessions: &[&Session]) -> String {
    let list = json_list(sessions, |s| {
        let (name, date) = (&s.exercise, s.date);
        format!(
            "{{\"exercise\":\"{name}\",\"date\":\"{date}\",\"week\":\"{}\",",
            date.monday()
        )
    });
    list + "\n"
}
