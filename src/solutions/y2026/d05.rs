//! Day 5: Rhythmic Factory
//! https://adventofcode.com/2026/day/5

use std::{collections::HashSet, num::ParseIntError, str::FromStr};

use fstrs::f;
#[derive(Debug)]
enum Action {
    Append(usize),
    Remove,
    Multiply(usize),
    Divide(usize),
    Octal,
    Replace(String, String),
}

impl FromStr for Action {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s.trim_matches(['[', ']']);

        Ok(if inner == "oct" {
            Self::Octal
        } else if inner == "bksp" {
            Self::Remove
        } else if let Some(v) = inner.strip_prefix('*') {
            Self::Multiply(v.parse()?)
        } else if let Some(v) = inner.strip_prefix('/') {
            Self::Divide(v.parse()?)
        } else if let Some((from, to)) = inner.split_once("->") {
            Self::Replace(from.to_owned(), to.to_owned())
        } else {
            Self::Append(inner.parse()?)
        })
    }
}

impl Action {
    fn apply_to(&self, value: usize) -> usize {
        match self {
            Action::Append(v) => f!(value "" v).parse::<usize>().unwrap(),
            Action::Remove => value / 10,
            Action::Multiply(v) => value * v,
            Action::Divide(v) => value / v,
            Action::Octal => f!(value:o).parse::<usize>().unwrap(),
            Action::Replace(from, to) => f!(value).replace(from, to).parse::<usize>().unwrap(),
        }
    }
}

fn parse_actions(input: &str) -> Vec<Action> {
    input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap()
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let actions = parse_actions(input);

    fn recurse(reached: &mut HashSet<usize>, value: usize, actions: &[Action], depth: usize) {
        reached.insert(value);
        if depth == 0 {
            return;
        };

        for action in actions {
            recurse(reached, action.apply_to(value), actions, depth - 1);
        }
    }

    let mut seen = HashSet::new();
    recurse(&mut seen, 0, &actions, 3);
    seen.iter().sum::<usize>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let actions = parse_actions(input);

    fn recurse(reached: &mut HashSet<usize>, value: usize, actions: &[Action]) {
        if value > 9999 || !reached.insert(value) {
            return;
        }

        for action in actions {
            recurse(reached, action.apply_to(value), actions);
        }
    }

    let mut seen = HashSet::new();
    recurse(&mut seen, 0, &actions);
    seen.iter().sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 5, 1, |i| part1(i).to_string());
    }

    #[test]
    fn part2_example() {
        check(2026, 5, 2, |i| part2(i).to_string());
    }
}
