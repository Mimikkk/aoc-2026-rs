//! Day 8: Word Pass
//! https://adventofcode.com/2026/day/8

use std::str::FromStr;

use fstrs::{print, println};

#[derive(Debug)]
struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for Parameters {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let (_, seed_str) = lines.next().unwrap().split_once("Seed: ").unwrap();
        let (_, start_str) = lines
            .next()
            .unwrap()
            .split_once("Password start: ")
            .unwrap();
        let (_, length_str) = lines
            .next()
            .unwrap()
            .split_once("Password length: ")
            .unwrap();

        Ok(Parameters {
            seed: seed_str.to_string(),
            start: start_str.parse().unwrap(),
            length: length_str.parse().unwrap(),
        })
    }
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let parameters = input.parse::<Parameters>().unwrap();

    let start_index = parameters.start - 1;
    let end_index = start_index + parameters.length;

    let mut str = parameters.seed.clone();

    let mut offset = 0;
    let mut i = 1;
    while str.len() < end_index {
        let chars: String = str[offset..offset + i].chars().rev().collect();
        str.push_str(&chars);
        offset += 1;
        i += 1;
    }

    str[start_index..end_index].to_string()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let _ = input;
    "todo"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 8, 1, |i| part1(i).to_string());
    }

    #[test]
    #[ignore = "part 2 not unlocked yet - rerun `aoc add` after solving part 1"]
    fn part2_example() {
        check(2026, 8, 2, |i| part2(i).to_string());
    }
}
