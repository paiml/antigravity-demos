// workout - my training log
// usage: see the bottom of main()
//
// the data file has one line per entry:
//   date;exercise;sets;reps;weight
// weight is in kg. if it ends with lb it is in pounds (gym in the hotel)

#![allow(clippy::all)] // old code, kept as it is: cleaning it up is what the demos do

use std::fs;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut cmd = "".to_string();
    if args.len() > 1 {
        cmd = args[1].clone();
    }
    if cmd == "log" {
        do_log(args);
    } else if cmd == "show" {
        do_show(args);
    } else if cmd == "week" {
        do_week(args);
    } else if cmd == "best" {
        do_best(args);
    } else if cmd == "import" {
        do_import(args);
    } else if cmd == "purge" {
        do_purge(args);
    } else {
        eprintln!("usage:");
        eprintln!("  workout log <exercise> --sets 5x5 --kg 80 --on <date>");
        eprintln!("  workout log <exercise> --sets 5x5 --lb 175 --on <date>");
        eprintln!("  workout show <exercise> [--json]");
        eprintln!("  workout week --of <date> [--json]");
        eprintln!("  workout best [--json]");
        eprintln!("  workout import <file.csv or ->");
        eprintln!("  workout purge --before <date>");
        exit(2);
    }
}

fn do_log(args: Vec<String>) {
    let mut name = "".to_string();
    let mut sets_text = "".to_string();
    let mut kg = "".to_string();
    let mut lb = "".to_string();
    let mut on = "".to_string();
    let mut i = 2;
    while i < args.len() {
        let a = args[i].clone();
        if a == "--sets" {
            if i + 1 >= args.len() {
                eprintln!("--sets needs a value");
                exit(2);
            }
            sets_text = args[i + 1].clone();
            i += 2;
            continue;
        }
        if a == "--kg" {
            if i + 1 >= args.len() {
                eprintln!("--kg needs a value");
                exit(2);
            }
            kg = args[i + 1].clone();
            i += 2;
            continue;
        }
        if a == "--lb" {
            if i + 1 >= args.len() {
                eprintln!("--lb needs a value");
                exit(2);
            }
            lb = args[i + 1].clone();
            i += 2;
            continue;
        }
        if a == "--on" {
            if i + 1 >= args.len() {
                eprintln!("--on needs a value");
                exit(2);
            }
            on = args[i + 1].clone();
            i += 2;
            continue;
        }
        if !a.starts_with("--") && name == "" {
            name = a;
            i += 1;
            continue;
        }
        eprintln!("unknown argument: {}", a);
        exit(2);
    }
    let mut ok = name != "";
    for c in name.chars() {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            ok = false;
        }
    }
    if !ok {
        eprintln!("bad exercise: {}", name);
        exit(2);
    }
    let sr: Vec<&str> = sets_text.split('x').collect();
    let mut s = 0;
    let mut r = 0;
    if sr.len() == 2 {
        s = sr[0].parse::<i32>().unwrap_or(0);
        r = sr[1].parse::<i32>().unwrap_or(0);
    }
    if s < 1 || r < 1 || s > 99 || r > 99 {
        eprintln!("bad sets: {}", sets_text);
        exit(2);
    }
    if (kg == "") == (lb == "") {
        eprintln!("give --kg or --lb");
        exit(2);
    }
    let mut w = kg.clone();
    if kg == "" {
        w = lb.clone();
    }
    let num = w.parse::<f64>().unwrap_or(0.0);
    if !(num > 0.0 && num < 1000.0) {
        eprintln!("bad weight: {}", w);
        exit(2);
    }
    // check the date
    let mut good = true;
    let mut y = 0;
    let mut m = 0;
    let mut d = 0;
    let dp: Vec<&str> = on.split('-').collect();
    if dp.len() != 3 || on.len() != 10 || dp[0].len() != 4 || dp[1].len() != 2 {
        good = false;
    } else {
        y = dp[0].parse::<i32>().unwrap_or(0);
        m = dp[1].parse::<i32>().unwrap_or(0);
        d = dp[2].parse::<i32>().unwrap_or(0);
    }
    if y < 1970 || y > 2099 || m < 1 || m > 12 || d < 1 {
        good = false;
    }
    if m == 1 || m == 3 || m == 5 || m == 7 || m == 8 || m == 10 || m == 12 {
        if d > 31 {
            good = false;
        }
    } else if m == 2 {
        if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
            if d > 29 {
                good = false;
            }
        } else if d > 28 {
            good = false;
        }
    } else if d > 30 {
        good = false;
    }
    if !good {
        eprintln!("bad date: {}", on);
        exit(2);
    }
    let file = std::env::var("WORKOUT_FILE").unwrap_or("workouts.csv".to_string());
    let mut text = fs::read_to_string(&file).unwrap_or("".to_string());
    let mut unit = "kg";
    if kg == "" {
        unit = "lb";
        text = text + &format!("{};{};{};{};{}lb\n", on, name, s, r, num);
    } else {
        text = text + &format!("{};{};{};{};{}\n", on, name, s, r, num);
    }
    if fs::write(&file, text).is_err() {
        eprintln!("cannot write {}", file);
        exit(1);
    }
    println!("logged {} {}x{} {} {} on {}", name, s, r, num, unit, on);
}

fn do_show(args: Vec<String>) {
    let mut name = "".to_string();
    let mut json = false;
    let mut i = 2;
    while i < args.len() {
        let a = args[i].clone();
        if a == "--json" {
            json = true;
            i += 1;
            continue;
        }
        if !a.starts_with("--") && name == "" {
            name = a;
            i += 1;
            continue;
        }
        eprintln!("unknown argument: {}", a);
        exit(2);
    }
    let mut ok = name != "";
    for c in name.chars() {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            ok = false;
        }
    }
    if !ok {
        eprintln!("bad exercise: {}", name);
        exit(2);
    }
    // read the file
    let file = std::env::var("WORKOUT_FILE").unwrap_or("workouts.csv".to_string());
    let mut dates: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut sets: Vec<i32> = Vec::new();
    let mut reps: Vec<i32> = Vec::new();
    let mut weights: Vec<f64> = Vec::new();
    let mut units: Vec<String> = Vec::new();
    let mut text = String::new();
    if std::path::Path::new(&file).exists() {
        text = match fs::read_to_string(&file) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("cannot read {}", file);
                exit(1);
            }
        };
    }
    let mut n = 0;
    for line in text.lines() {
        n += 1;
        let p: Vec<&str> = line.split(";").collect();
        if p.len() != 5 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        let mut w = p[4].to_string();
        let mut u = "kg".to_string();
        if w.ends_with("lb") {
            w = w[..w.len() - 2].to_string();
            u = "lb".to_string();
        }
        let s = p[2].parse::<i32>().unwrap_or(0);
        let r = p[3].parse::<i32>().unwrap_or(0);
        let kg = w.parse::<f64>().unwrap_or(0.0);
        if s == 0 || r == 0 || kg == 0.0 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        dates.push(p[0].to_string());
        names.push(p[1].to_string());
        sets.push(s);
        reps.push(r);
        weights.push(kg);
        units.push(u);
    }
    // sort by date
    let mut a = 0;
    while a < dates.len() {
        let mut b = 0;
        while b + 1 < dates.len() {
            if dates[b] > dates[b + 1] {
                dates.swap(b, b + 1);
                names.swap(b, b + 1);
                sets.swap(b, b + 1);
                reps.swap(b, b + 1);
                weights.swap(b, b + 1);
                units.swap(b, b + 1);
            }
            b += 1;
        }
        a += 1;
    }
    let mut count = 0;
    let mut last = "".to_string();
    if json {
        print!("{{\"exercise\":\"{}\",\"sessions\":[", name);
    } else {
        println!("{}", name);
    }
    let mut k = 0;
    while k < dates.len() {
        if names[k] != name {
            k += 1;
            continue;
        }
        // monday of the week, with the day number formula from the internet
        let y = dates[k][0..4].parse::<i64>().unwrap_or(1970);
        let m = dates[k][5..7].parse::<i64>().unwrap_or(1);
        let d = dates[k][8..10].parse::<i64>().unwrap_or(1);
        let mut yy = y;
        if m <= 2 {
            yy -= 1;
        }
        let era = yy / 400;
        let yoe = yy - era * 400;
        let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146097 + doe - 719468;
        let monday = days - (days + 3) % 7;
        // and back to a date
        let z = monday + 719468;
        let era = z / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let dd = doy - (153 * mp + 2) / 5 + 1;
        let mut mm = mp + 3;
        let mut yy = yoe + era * 400;
        if mm > 12 {
            mm -= 12;
            yy += 1;
        }
        let week = format!("{:04}-{:02}-{:02}", yy, mm, dd);
        if json {
            if count > 0 {
                print!(",");
            }
            print!("{{\"date\":\"{}\",\"week\":\"{}\",", dates[k], week);
            print!("\"sets\":{},\"reps\":{},", sets[k], reps[k]);
            print!("\"weight\":{},\"unit\":\"{}\"}}", weights[k], units[k]);
        } else {
            if week != last {
                println!("week of {}", week);
                last = week;
            }
            print!("  {}  {}x{}", dates[k], sets[k], reps[k]);
            println!("  {} {}", weights[k], units[k]);
        }
        count += 1;
        k += 1;
    }
    if json {
        println!("]}}");
    } else {
        println!("{} sessions", count);
    }
}

fn do_week(args: Vec<String>) {
    let mut of = "".to_string();
    let mut json = false;
    let mut i = 2;
    while i < args.len() {
        let a = args[i].clone();
        if a == "--of" {
            if i + 1 >= args.len() {
                eprintln!("--of needs a value");
                exit(2);
            }
            of = args[i + 1].clone();
            i += 2;
            continue;
        }
        if a == "--json" {
            json = true;
            i += 1;
            continue;
        }
        eprintln!("unknown argument: {}", a);
        exit(2);
    }
    // check the date
    let mut good = true;
    let mut y = 0;
    let mut m = 0;
    let mut d = 0;
    let dp: Vec<&str> = of.split('-').collect();
    if dp.len() != 3 || of.len() != 10 || dp[0].len() != 4 || dp[1].len() != 2 {
        good = false;
    } else {
        y = dp[0].parse::<i32>().unwrap_or(0);
        m = dp[1].parse::<i32>().unwrap_or(0);
        d = dp[2].parse::<i32>().unwrap_or(0);
    }
    if y < 1970 || y > 2099 || m < 1 || m > 12 || d < 1 {
        good = false;
    }
    let ml = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if good && d > ml[(m - 1) as usize] {
        if !(m == 2 && d == 29 && y % 4 == 0) {
            good = false;
        }
    }
    if !good {
        eprintln!("bad date: {}", of);
        exit(2);
    }
    // walk back to monday
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    loop {
        let mut yy = y;
        if m < 3 {
            yy -= 1;
        }
        let wd = (yy + yy / 4 - yy / 100 + yy / 400 + t[(m - 1) as usize] + d) % 7;
        if wd == 1 {
            break;
        }
        d -= 1;
        if d == 0 {
            m -= 1;
            if m == 0 {
                m = 12;
                y -= 1;
            }
            d = ml[(m - 1) as usize];
            if m == 2 && y % 4 == 0 {
                d = 29;
            }
        }
    }
    let from = format!("{:04}-{:02}-{:02}", y, m, d);
    // and six days on to sunday
    let mut q = 0;
    while q < 6 {
        d += 1;
        let mut len = 31;
        if m == 4 || m == 6 || m == 9 || m == 11 {
            len = 30;
        }
        if m == 2 {
            len = 28;
            if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                len = 29;
            }
        }
        if d > len {
            d = 1;
            m += 1;
            if m > 12 {
                m = 1;
                y += 1;
            }
        }
        q += 1;
    }
    let to = format!("{:04}-{:02}-{:02}", y, m, d);
    // read the file
    let file = std::env::var("WORKOUT_FILE").unwrap_or("workouts.csv".to_string());
    let mut dates: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut sets: Vec<i32> = Vec::new();
    let mut reps: Vec<i32> = Vec::new();
    let mut weights: Vec<f64> = Vec::new();
    let mut units: Vec<String> = Vec::new();
    let mut text = String::new();
    if std::path::Path::new(&file).exists() {
        text = match fs::read_to_string(&file) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("cannot read {}", file);
                exit(1);
            }
        };
    }
    let mut n = 0;
    for line in text.lines() {
        n += 1;
        let p: Vec<&str> = line.split(";").collect();
        if p.len() != 5 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        let mut w = p[4].to_string();
        let mut u = "kg".to_string();
        if w.ends_with("lb") {
            w = w[..w.len() - 2].to_string();
            u = "lb".to_string();
        }
        let s = p[2].parse::<i32>().unwrap_or(0);
        let r = p[3].parse::<i32>().unwrap_or(0);
        let kg = w.parse::<f64>().unwrap_or(0.0);
        if s == 0 || r == 0 || kg == 0.0 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        dates.push(p[0].to_string());
        names.push(p[1].to_string());
        sets.push(s);
        reps.push(r);
        weights.push(kg);
        units.push(u);
    }
    // sort by date
    let mut a = 0;
    while a < dates.len() {
        let mut b = 0;
        while b + 1 < dates.len() {
            if dates[b] > dates[b + 1] {
                dates.swap(b, b + 1);
                names.swap(b, b + 1);
                sets.swap(b, b + 1);
                reps.swap(b, b + 1);
                weights.swap(b, b + 1);
                units.swap(b, b + 1);
            }
            b += 1;
        }
        a += 1;
    }
    if json {
        print!("{{\"from\":\"{}\",\"to\":\"{}\",\"sessions\":[", from, to);
    } else {
        println!("week {} to {}", from, to);
    }
    let mut count = 0;
    let mut total = 0.0;
    let mut k = 0;
    while k < dates.len() {
        if dates[k] >= from && dates[k] <= to {
            if json {
                if count > 0 {
                    print!(",");
                }
                print!("{{\"date\":\"{}\",\"exercise\":\"{}\",", dates[k], names[k]);
                print!("\"sets\":{},\"reps\":{},", sets[k], reps[k]);
                print!("\"weight\":{},\"unit\":\"{}\"}}", weights[k], units[k]);
            } else {
                print!("  {}  {}  {}x{}", dates[k], names[k], sets[k], reps[k]);
                println!("  {} {}", weights[k], units[k]);
            }
            total += weights[k] * sets[k] as f64 * reps[k] as f64;
            count += 1;
        }
        k += 1;
    }
    if json {
        println!("],\"count\":{},\"total_kg\":{:.1}}}", count, total);
    } else {
        println!("{} sessions, {:.1} kg moved", count, total);
    }
}

fn do_best(args: Vec<String>) {
    let mut json = false;
    let mut i = 2;
    while i < args.len() {
        let a = args[i].clone();
        if a == "--json" {
            json = true;
            i += 1;
            continue;
        }
        eprintln!("unknown argument: {}", a);
        exit(2);
    }
    // read the file
    let file = std::env::var("WORKOUT_FILE").unwrap_or("workouts.csv".to_string());
    let mut dates: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut sets: Vec<i32> = Vec::new();
    let mut reps: Vec<i32> = Vec::new();
    let mut weights: Vec<f64> = Vec::new();
    let mut units: Vec<String> = Vec::new();
    let mut text = String::new();
    if std::path::Path::new(&file).exists() {
        text = match fs::read_to_string(&file) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("cannot read {}", file);
                exit(1);
            }
        };
    }
    let mut n = 0;
    for line in text.lines() {
        n += 1;
        let p: Vec<&str> = line.split(";").collect();
        if p.len() != 5 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        let mut w = p[4].to_string();
        let mut u = "kg".to_string();
        if w.ends_with("lb") {
            w = w[..w.len() - 2].to_string();
            u = "lb".to_string();
        }
        let s = p[2].parse::<i32>().unwrap_or(0);
        let r = p[3].parse::<i32>().unwrap_or(0);
        let kg = w.parse::<f64>().unwrap_or(0.0);
        if s == 0 || r == 0 || kg == 0.0 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        dates.push(p[0].to_string());
        names.push(p[1].to_string());
        sets.push(s);
        reps.push(r);
        weights.push(kg);
        units.push(u);
    }
    // sort by date
    let mut a = 0;
    while a < dates.len() {
        let mut b = 0;
        while b + 1 < dates.len() {
            if dates[b] > dates[b + 1] {
                dates.swap(b, b + 1);
                names.swap(b, b + 1);
                sets.swap(b, b + 1);
                reps.swap(b, b + 1);
                weights.swap(b, b + 1);
                units.swap(b, b + 1);
            }
            b += 1;
        }
        a += 1;
    }
    // all exercises, a to z
    let mut all: Vec<String> = Vec::new();
    for x in &names {
        if !all.contains(x) {
            all.push(x.clone());
        }
    }
    all.sort();
    if json {
        print!("[");
    }
    let mut first = true;
    for x in &all {
        let mut top = 0.0;
        let mut at = 0;
        let mut k = 0;
        while k < dates.len() {
            if &names[k] == x {
                let mut v = weights[k];
                if units[k] == "lb" {
                    v = v * 0.45359237;
                }
                if v > top {
                    top = v;
                    at = k;
                }
            }
            k += 1;
        }
        // monday again: count the days from 1 january 1970, a thursday
        let mut y = 1970;
        let mut m = 1;
        let mut d = 1;
        let mut wd = 4;
        let mut week = "1969-12-29".to_string();
        loop {
            let today = format!("{:04}-{:02}-{:02}", y, m, d);
            if wd == 1 {
                week = today.clone();
            }
            if today >= dates[at] {
                break;
            }
            wd = (wd + 1) % 7;
            d += 1;
            let mut len = 31;
            if m == 4 || m == 6 || m == 9 || m == 11 {
                len = 30;
            }
            if m == 2 {
                len = 28;
                if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                    len = 29;
                }
            }
            if d > len {
                d = 1;
                m += 1;
            }
            if m > 12 {
                m = 1;
                y += 1;
            }
        }
        if json {
            if !first {
                print!(",");
            }
            print!("{{\"exercise\":\"{}\",\"date\":\"{}\",", x, dates[at]);
            print!("\"week\":\"{}\",\"sets\":{},", week, sets[at]);
            print!("\"reps\":{},\"weight\":{},", reps[at], weights[at]);
            print!("\"unit\":\"{}\"}}", units[at]);
        } else {
            print!("{}  {} {}", x, weights[at], units[at]);
            print!("  {}x{}  {}", sets[at], reps[at], dates[at]);
            println!("  week of {}", week);
        }
        first = false;
    }
    if json {
        println!("]");
    } else if first {
        println!("nothing logged");
    }
}

fn do_import(args: Vec<String>) {
    let mut name = "".to_string();
    let mut i = 2;
    while i < args.len() {
        let a = args[i].clone();
        if !a.starts_with("--") && name == "" {
            name = a;
            i += 1;
            continue;
        }
        eprintln!("unknown argument: {}", a);
        exit(2);
    }
    if name == "" {
        eprintln!("import needs a file");
        exit(2);
    }
    let read = if name == "-" {
        std::io::read_to_string(std::io::stdin())
    } else {
        fs::read_to_string(&name)
    };
    let input = match read {
        Ok(t) => t,
        Err(_) => {
            eprintln!("cannot read {}", name);
            exit(1);
        }
    };
    let file = std::env::var("WORKOUT_FILE").unwrap_or("workouts.csv".to_string());
    let mut text = fs::read_to_string(&file).unwrap_or("".to_string());
    let mut n = 0;
    let mut imported = 0;
    let mut skipped = 0;
    for line in input.lines() {
        n += 1;
        if line == "" || line == "date,exercise,sets,weight" {
            continue;
        }
        let p: Vec<&str> = line.split(",").collect();
        if p.len() != 4 {
            eprintln!("line {}: needs 4 fields: {}", n, line);
            skipped += 1;
            continue;
        }
        let on = p[0];
        let ex = p[1];
        // check the date
        let mut good = true;
        let mut y = 0;
        let mut m = 0;
        let mut d = 0;
        let dp: Vec<&str> = on.split('-').collect();
        if dp.len() != 3 || on.len() != 10 || dp[0].len() != 4 || dp[1].len() != 2 {
            good = false;
        } else {
            y = dp[0].parse::<i32>().unwrap_or(0);
            m = dp[1].parse::<i32>().unwrap_or(0);
            d = dp[2].parse::<i32>().unwrap_or(0);
        }
        if y < 1970 || y > 2099 || m < 1 || m > 12 || d < 1 {
            good = false;
        }
        if m == 1 || m == 3 || m == 5 || m == 7 || m == 8 || m == 10 || m == 12 {
            if d > 31 {
                good = false;
            }
        } else if m == 2 {
            if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                if d > 29 {
                    good = false;
                }
            } else if d > 28 {
                good = false;
            }
        } else if d > 30 {
            good = false;
        }
        if !good {
            eprintln!("line {}: bad date: {}", n, on);
            skipped += 1;
            continue;
        }
        let mut ok = ex != "";
        for c in ex.chars() {
            if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                ok = false;
            }
        }
        if !ok {
            eprintln!("line {}: bad exercise: {}", n, ex);
            skipped += 1;
            continue;
        }
        let sr: Vec<&str> = p[2].split('x').collect();
        let mut s = 0;
        let mut r = 0;
        if sr.len() == 2 {
            s = sr[0].parse::<i32>().unwrap_or(0);
            r = sr[1].parse::<i32>().unwrap_or(0);
        }
        if s < 1 || r < 1 || s > 99 || r > 99 {
            eprintln!("line {}: bad sets: {}", n, p[2]);
            skipped += 1;
            continue;
        }
        let mut w = p[3].to_string();
        let mut lb = "";
        if w.ends_with("kg") {
            w = w[..w.len() - 2].to_string();
        } else if w.ends_with("lb") {
            w = w[..w.len() - 2].to_string();
            lb = "lb";
        }
        let num = w.parse::<f64>().unwrap_or(0.0);
        if !(num > 0.0 && num < 1000.0) {
            eprintln!("line {}: bad weight: {}", n, p[3]);
            skipped += 1;
            continue;
        }
        text = text + &format!("{};{};{};{};{}{}\n", on, ex, s, r, num, lb);
        imported += 1;
    }
    if fs::write(&file, text).is_err() {
        eprintln!("cannot write {}", file);
        exit(1);
    }
    println!("imported {}, skipped {}", imported, skipped);
    if skipped > 0 {
        exit(1);
    }
}

fn do_purge(args: Vec<String>) {
    let mut before = "".to_string();
    let mut i = 2;
    while i < args.len() {
        let a = args[i].clone();
        if a == "--before" {
            if i + 1 >= args.len() {
                eprintln!("--before needs a value");
                exit(2);
            }
            before = args[i + 1].clone();
            i += 2;
            continue;
        }
        eprintln!("unknown argument: {}", a);
        exit(2);
    }
    // check the date
    let mut good = true;
    let mut y = 0;
    let mut m = 0;
    let mut d = 0;
    let dp: Vec<&str> = before.split('-').collect();
    if dp.len() != 3 || before.len() != 10 || dp[0].len() != 4 || dp[1].len() != 2 {
        good = false;
    } else {
        y = dp[0].parse::<i32>().unwrap_or(0);
        m = dp[1].parse::<i32>().unwrap_or(0);
        d = dp[2].parse::<i32>().unwrap_or(0);
    }
    if y < 1970 || y > 2099 || m < 1 || m > 12 || d < 1 {
        good = false;
    }
    if m == 1 || m == 3 || m == 5 || m == 7 || m == 8 || m == 10 || m == 12 {
        if d > 31 {
            good = false;
        }
    } else if m == 2 {
        if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
            if d > 29 {
                good = false;
            }
        } else if d > 28 {
            good = false;
        }
    } else if d > 30 {
        good = false;
    }
    if !good {
        eprintln!("bad date: {}", before);
        exit(2);
    }
    // read the file
    let file = std::env::var("WORKOUT_FILE").unwrap_or("workouts.csv".to_string());
    let mut dates: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut sets: Vec<i32> = Vec::new();
    let mut reps: Vec<i32> = Vec::new();
    let mut weights: Vec<f64> = Vec::new();
    let mut units: Vec<String> = Vec::new();
    let mut text = String::new();
    if std::path::Path::new(&file).exists() {
        text = match fs::read_to_string(&file) {
            Ok(t) => t,
            Err(_) => {
                eprintln!("cannot read {}", file);
                exit(1);
            }
        };
    }
    let mut n = 0;
    for line in text.lines() {
        n += 1;
        let p: Vec<&str> = line.split(";").collect();
        if p.len() != 5 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        let mut w = p[4].to_string();
        let mut u = "kg".to_string();
        if w.ends_with("lb") {
            w = w[..w.len() - 2].to_string();
            u = "lb".to_string();
        }
        let s = p[2].parse::<i32>().unwrap_or(0);
        let r = p[3].parse::<i32>().unwrap_or(0);
        let kg = w.parse::<f64>().unwrap_or(0.0);
        if s == 0 || r == 0 || kg == 0.0 {
            eprintln!("{}: line {} is broken", file, n);
            exit(1);
        }
        dates.push(p[0].to_string());
        names.push(p[1].to_string());
        sets.push(s);
        reps.push(r);
        weights.push(kg);
        units.push(u);
    }
    let mut text = "".to_string();
    let mut purged = 0;
    let mut kept = 0;
    let mut k = 0;
    while k < dates.len() {
        if dates[k] < before {
            purged += 1;
        } else {
            let mut lb = "";
            if units[k] == "lb" {
                lb = "lb";
            }
            text = text + &format!("{};{};{}", dates[k], names[k], sets[k]);
            text = text + &format!(";{};{}{}\n", reps[k], weights[k], lb);
            kept += 1;
        }
        k += 1;
    }
    if fs::write(&file, text).is_err() {
        eprintln!("cannot write {}", file);
        exit(1);
    }
    println!("purged {}, kept {}", purged, kept);
}
