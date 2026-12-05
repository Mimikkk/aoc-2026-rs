//! Day 5: Rhythmic Factory
//! https://adventofcode.com/2026/day/5

use std::{collections::HashSet, num::ParseIntError, str::FromStr};

use fstrs::f;
#[derive(Debug)]
enum Action {
    AppendDigit(usize),
    RemoveDigit,
    Multiply(usize),
    IntegerDivide(usize),
    ConvertToOctal,
    ConvertToDigits(usize, usize),
}

impl FromStr for Action {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s.get(1..s.len().saturating_sub(1)).unwrap_or("");

        if inner == "oct" {
            return Ok(Action::ConvertToOctal);
        }

        if inner == "bksp" {
            return Ok(Action::RemoveDigit);
        }

        if let Some(value) = inner.strip_prefix('*') {
            return Ok(Action::Multiply(value.parse()?));
        }

        if let Some(value) = inner.strip_prefix('/') {
            return Ok(Action::IntegerDivide(value.parse()?));
        }

        if let Some((from, to)) = inner.split_once("->") {
            return Ok(Action::ConvertToDigits(from.parse()?, to.parse()?));
        }

        Ok(Action::AppendDigit(inner.parse()?))
    }
}

impl Action {
    fn apply_to(&self, value: usize) -> usize {
        match self {
            Action::AppendDigit(v) => (value.to_string() + &v.to_string())
                .parse::<usize>()
                .unwrap(),
            Action::RemoveDigit => value / 10,
            Action::Multiply(v) => value * v,
            Action::IntegerDivide(v) => value / v,
            Action::ConvertToOctal => f!(value:o).parse::<usize>().unwrap(),
            Action::ConvertToDigits(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<usize>()
                .unwrap(),
        }
    }
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let available_actions: Vec<Action> = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap();

    fn recurse(reached: &mut HashSet<usize>, value: usize, actions: &[Action], depth: usize) {
        reached.insert(value);
        if depth == 0 {
            return;
        };

        for action in actions {
            recurse(reached, action.apply_to(value), actions, depth - 1);
        }
    }

    let mut reached = HashSet::new();
    recurse(&mut reached, 0, &available_actions, 3);
    reached.iter().sum::<usize>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let available_actions: Vec<Action> = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap();

    fn recurse(reached: &mut HashSet<usize>, value: usize, actions: &[Action]) {
        if value > 9999 {
            return;
        }

        let already_there = reached.insert(value);
        if !already_there {
            return;
        }

        for action in actions {
            recurse(reached, action.apply_to(value), actions);
        }
    }

    let mut reached = HashSet::new();
    recurse(&mut reached, 0, &available_actions);
    reached.iter().sum::<usize>()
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
