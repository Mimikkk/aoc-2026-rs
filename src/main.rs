mod scaffold;
mod solutions;
mod web;

use std::{path::Path, process::Command, time::Instant};

const USAGE: &str = "\
Advent of Code helper

usage:
  aoc add <yy/d>             download puzzle + input, create the solution file with example tests
                             (rerun after solving part 1 to fill in the part 2 test)
  aoc run [yy/d | yy | all] [part]
                             run solutions on your input (default: most recently added day)
  aoc test [yy/d]            run the example tests for a day (default: most recently added day)
  aoc login                  log in again / replace the stored session cookie

examples:
  aoc add 26/1
  aoc run 26/1 2
  aoc run 2026

env:
  AOC_SESSION   session cookie to use instead of the stored one";

/// The project directory, baked in at compile time so an installed `aoc` works from anywhere.
pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let result = match args.first().map(String::as_str) {
        Some("add") => match rest {
            [target] => day_target(target).and_then(|(y, d)| scaffold::add(y, d)),
            _ => Err("usage: aoc add <yy/d>".into()),
        },
        Some("run") => run(rest),
        Some("test") => test(rest),
        Some("login") => web::login().map(drop),
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            Ok(())
        }
        _ => {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------- targets

/// `26/1`, `2026/1`, `26` or `2026` -> (year, day?)
fn parse_target(s: &str) -> Result<(u16, Option<u8>), String> {
    let bad = || format!("invalid target {s:?}, expected yy/d (e.g. 26/1) or a year");
    let (y, d) = match s.split_once('/') {
        Some((y, d)) => (y, Some(d)),
        None => (s, None),
    };
    let year: u16 = y.parse().map_err(|_| bad())?;
    let year = if year < 100 { 2000 + year } else { year };
    if year < 2015 {
        return Err(format!("Advent of Code started in 2015, got {year}"));
    }
    let day = match d {
        None => None,
        Some(d) => {
            let day: u8 = d.parse().map_err(|_| bad())?;
            let max = if year >= 2025 { 12 } else { 25 };
            if !(1..=max).contains(&day) {
                return Err(format!("{year} has days 1-{max}, got {day}"));
            }
            Some(day)
        }
    };
    Ok((year, day))
}

fn day_target(s: &str) -> Result<(u16, u8), String> {
    match parse_target(s)? {
        (y, Some(d)) => Ok((y, d)),
        (_, None) => Err(format!("{s:?} is missing the day, e.g. {s}/1")),
    }
}

fn latest_day() -> Result<(u16, u8), String> {
    scaffold::existing_days()
        .last()
        .copied()
        .ok_or_else(|| "no days added yet - start with `aoc add yy/d`".into())
}

// ---------------------------------------------------------------- run / test

/// True when this binary was built inside the project (`cargo run`), false for an installed copy.
fn is_project_build() -> bool {
    let target = root().join("target").canonicalize();
    let exe = std::env::current_exe().and_then(|e| e.canonicalize());
    matches!((exe, target), (Ok(e), Ok(t)) if e.starts_with(&t))
}

fn cargo(args: &[&str], extra: &[String]) -> Result<(), String> {
    let manifest = root().join("Cargo.toml");
    let status = Command::new("cargo")
        .args(args)
        .arg("--manifest-path")
        .arg(&manifest)
        .args(extra)
        .status()
        .map_err(|e| format!("failed to start cargo: {e}"))?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    // An installed `aoc` has stale solutions compiled in, so rebuild + run via cargo instead.
    if !is_project_build() {
        let mut extra = vec!["--".to_string(), "run".to_string()];
        extra.extend_from_slice(args);
        return cargo(&["run", "--release", "--quiet"], &extra);
    }

    let (selected, part): (Vec<_>, Option<u8>) = {
        let part = match args.get(1) {
            Some(p) => Some(
                p.parse()
                    .ok()
                    .filter(|p| (1..=2).contains(p))
                    .ok_or("part must be 1 or 2")?,
            ),
            None => None,
        };
        let all = solutions::ALL.iter();
        let selected = match args.first().map(String::as_str) {
            Some("all") => all.collect(),
            Some(t) => match parse_target(t)? {
                (y, None) => all.filter(|e| e.0 == y).collect(),
                (y, Some(d)) => all.filter(|e| (e.0, e.1) == (y, d)).collect(),
            },
            None => {
                let (y, d) = latest_day()?;
                all.filter(|e| (e.0, e.1) == (y, d)).collect()
            }
        };
        (selected, part)
    };
    if selected.is_empty() {
        return Err(format!(
            "nothing to run - add it first with `aoc add {}`",
            args.first().map_or("yy/d", |s| s.as_str())
        ));
    }

    let start = Instant::now();
    for &&(year, day, p1, p2) in &selected {
        let input = web::input(year, day)?;
        println!("== {year} day {day:02} ==");
        if part.is_none_or(|p| p == 1) {
            timed("part 1", || p1(&input));
        }
        if part.is_none_or(|p| p == 2) {
            timed("part 2", || p2(&input));
        }
    }
    if selected.len() > 1 {
        println!("\ntotal: {:.2?}", start.elapsed());
    }
    Ok(())
}

fn timed(label: &str, f: impl FnOnce() -> String) {
    let start = Instant::now();
    let out = f();
    println!("{label}: {out:<20} ({:.2?})", start.elapsed());
}

fn test(args: &[String]) -> Result<(), String> {
    let (year, day) = match args.first() {
        Some(t) => day_target(t)?,
        None => latest_day()?,
    };
    if !scaffold::solution_path(year, day).exists() {
        return Err(format!(
            "no solution for {year} day {day} - run `aoc add {}/{day}` first",
            year % 100
        ));
    }
    cargo(&["test"], &[format!("solutions::y{year}::d{day:02}::")])
}

#[cfg(test)]
mod tests {
    use super::parse_target;

    #[test]
    fn targets() {
        assert_eq!(parse_target("26/1"), Ok((2026, Some(1))));
        assert_eq!(parse_target("2026/12"), Ok((2026, Some(12))));
        assert_eq!(parse_target("24/25"), Ok((2024, Some(25))));
        assert_eq!(parse_target("26"), Ok((2026, None)));
        assert!(parse_target("26/13").is_err());
        assert!(parse_target("14/1").is_err());
        assert!(parse_target("x/1").is_err());
    }
}
