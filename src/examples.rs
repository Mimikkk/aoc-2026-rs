//! Puzzle examples stored as JSON in `examples/<year>/dayNN.json`:
//!
//! ```json
//! {
//!   "part1": [{ "input": ["line 1", "line 2"], "answer": "42" }],
//!   "part2": []
//! }
//! ```
//!
//! `input` is either an array of lines or a single string; `answer` is a string or number.

use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::root;

#[derive(Serialize, Deserialize, Default)]
pub struct Examples {
    #[serde(default)]
    pub part1: Vec<Example>,
    #[serde(default)]
    pub part2: Vec<Example>,
}

#[derive(Serialize, Deserialize)]
pub struct Example {
    pub input: Input,
    #[serde(default)]
    pub answer: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Input {
    Lines(Vec<String>),
    Text(String),
}

impl Input {
    pub fn from_text(s: &str) -> Self {
        let s = s.strip_suffix('\n').unwrap_or(s);
        Input::Lines(s.split('\n').map(String::from).collect())
    }

    pub fn text(&self) -> String {
        match self {
            Input::Lines(lines) => lines.join("\n") + "\n",
            Input::Text(t) => t.clone(),
        }
    }
}

impl Examples {
    pub fn part(&self, part: u8) -> &[Example] {
        if part == 1 { &self.part1 } else { &self.part2 }
    }
}

impl Example {
    /// Expected answer as a string, `None` if it has not been filled in.
    pub fn expected(&self) -> Option<String> {
        match &self.answer {
            None | Some(serde_json::Value::Null) => None,
            Some(serde_json::Value::String(s)) => Some(s.clone()),
            Some(other) => Some(other.to_string()),
        }
    }

    pub fn new(input: &str, answer: Option<&str>) -> Self {
        Example {
            input: Input::from_text(input),
            answer: answer.map(|a| a.into()),
        }
    }
}

pub fn path(year: u16, day: u8) -> PathBuf {
    root().join(format!("examples/{year}/day{day:02}.json"))
}

/// Examples for a day; an empty set if the file does not exist yet.
pub fn load(year: u16, day: u8) -> Result<Examples, String> {
    let path = path(year, day);
    match fs::read_to_string(&path) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Examples::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

pub fn save(year: u16, day: u8, examples: &Examples) -> Result<(), String> {
    let path = path(year, day);
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(examples).map_err(|e| e.to_string())?;
    fs::write(&path, json + "\n").map_err(|e| e.to_string())
}

/// Runs `solve` on every example of `part` and asserts the expected answers.
#[cfg(test)]
pub fn check(year: u16, day: u8, part: u8, solve: impl Fn(&str) -> String) {
    let file = path(year, day);
    let examples = load(year, day).unwrap_or_else(|e| panic!("{e}"));
    let list = examples.part(part);
    assert!(
        !list.is_empty(),
        "no part {part} examples in {}",
        file.display()
    );
    for (i, example) in list.iter().enumerate() {
        let expected = example.expected().unwrap_or_else(|| {
            panic!(
                "part {part} example #{}: fill in \"answer\" in {}",
                i + 1,
                file.display()
            )
        });
        assert_eq!(
            solve(&example.input.text()),
            expected,
            "part {part} example #{}",
            i + 1
        );
    }
}
