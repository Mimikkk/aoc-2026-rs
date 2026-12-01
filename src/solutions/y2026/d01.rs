//! Day 1: Dusty Shed
//! https://adventofcode.com/2026/day/1
// identify the three most common IDs in the list. For example:

use std::{cmp::Reverse, collections::HashMap};

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut counts = HashMap::<i32, u32>::new();
    for id in input.lines() {
        *counts.entry(id.parse().unwrap()).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|&(id, n)| (Reverse(n), id));
    counts.iter().take(3).map(|(id, _)| id).product::<i32>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let mut counts = HashMap::<i32, u32>::new();
    for id in input.lines() {
        *counts.entry(id.parse().unwrap()).or_default() += 1;
    }

    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|&(id, n)| (n, id));
    counts.iter().take(3).map(|(id, _)| id).product::<i32>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 1, 1, |i| part1(i).to_string());
    }

    #[test]
    #[ignore = "part 2 not unlocked yet - rerun `aoc add` after solving part 1"]
    fn part2_example() {
        check(2026, 1, 2, |i| part2(i).to_string());
    }
}
