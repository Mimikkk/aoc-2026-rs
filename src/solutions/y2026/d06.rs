//! Day 6: Obscured Airfield
//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, HashSet};

use fstrs::println;

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

    for str in input.lines() {
        let (a, b) = str.split_once("-").unwrap();

        let source = a.parse::<usize>().unwrap();
        let destinations = b.split(',').map(|s| s.parse::<usize>().unwrap());

        for destination in destinations.clone() {
            connections.entry(destination).or_default().push(source);
        }

        connections.entry(source).or_default().extend(destinations);
    }

    let count = connections.len();
    let max_size = connections.iter().fold(0, |a, b| a.max(b.1.len()));
    let starts = connections.iter().filter(|x| x.1.len() == max_size);
    let target_span = count.isqrt();

    for (source, destinations) in starts {
        let mut visited = HashSet::from([*source]);
        let mut level = destinations.clone();
        let mut passes = 0;

        while !level.is_empty() {
            let mut next = Vec::new();
            passes += 1;

            for destination in level {
                if !visited.insert(destination) {
                    continue;
                }

                if let Some(nodes) = connections.get(&destination) {
                    next.extend(nodes);
                }
            }

            level = next;
        }

        if passes == target_span {
            return *source;
        }
    }

    panic!("none")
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
        check(2026, 6, 1, |i| part1(i).to_string());
    }

    #[test]
    #[ignore = "part 2 not unlocked yet - rerun `aoc add` after solving part 1"]
    fn part2_example() {
        check(2026, 6, 2, |i| part2(i).to_string());
    }
}
