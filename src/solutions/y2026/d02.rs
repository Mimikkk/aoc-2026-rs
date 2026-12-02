//! Day 2: Fulminating Farmland
//! https://adventofcode.com/2026/day/2

use std::collections::HashMap;

const WAYPOINT_ORDER: &str = "roygbv";

fn waypoint_index_of(c: char) -> usize {
    WAYPOINT_ORDER.find(c).unwrap()
}

fn distance_of(program: impl IntoIterator<Item = usize>) -> usize {
    let n = WAYPOINT_ORDER.len();
    let mut at = 0;

    let mut total = 0;
    for to in program {
        total += (to + n - 1 - at) % n + 1;
        at = to;
    }
    total
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    distance_of(input.trim().chars().map(waypoint_index_of))
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let mut counts = HashMap::<usize, usize>::new();
    for i in input.trim().chars().map(waypoint_index_of) {
        *counts.entry(i).or_default() += 1;
    }

    let n = WAYPOINT_ORDER.len();
    let mut order: Vec<_> = counts.into_iter().collect();
    order.sort_by_key(|&(i, _)| (n - i) % n);

    let lap_distance: usize = order.iter().map(|&(_, c)| (c - 1) * n).sum();

    distance_of(order.into_iter().map(|(i, _)| i)) + lap_distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 2, 1, |i| part1(i).to_string());
    }

    #[test]
    #[ignore = "part 2 not unlocked yet - rerun `aoc add` after solving part 1"]
    fn part2_example() {
        check(2026, 2, 2, |i| part2(i).to_string());
    }
}
