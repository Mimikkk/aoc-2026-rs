//! Day 8: Word Pass
//! https://adventofcode.com/2026/day/8

use std::str::FromStr;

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
    let Parameters { seed, length, start } = input.parse().unwrap();

    let start_index = start - 1;
    let end_index = start_index + length;

    let mut str = seed.clone();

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

fn size_of_step(step: usize) -> usize {
    step * (step + 1) / 2
}

fn char_at(seed: &str, position: usize) -> char {
    if position < seed.len() {
        return seed.chars().nth(position).unwrap() ;
    }

    let i = position - seed.len();
    let previous_step = ((8 * i + 1).isqrt() - 1) / 2;
    let step = previous_step + 1;
    let index_in_chunk = i - size_of_step(previous_step);

    char_at(seed, 2 * step - 2 - index_in_chunk)
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let Parameters { seed, length, start } = input.parse().unwrap();

    let start_index = start + 100_000_000_000_000 - 1;
    let end_index = start_index + length;

    (start_index..end_index).map(|i| char_at(&seed, i)).collect::<String>()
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
    fn part2_example() {
        check(2026, 8, 2, |i| part2(i).to_string());
    }
}
