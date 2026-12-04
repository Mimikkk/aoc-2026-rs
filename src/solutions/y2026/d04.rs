//! Day 4: Perilous Pier
//! https://adventofcode.com/2026/day/4

use fstrs::{eprintln, f, println};

const COLORS: &str = "roygbv";

fn can_fit(barcode: &[u8], size: usize) -> bool {
    let mut slots = vec![b'?'; size];

    for (offset, &color) in barcode.iter().enumerate() {
        if color == b'?' {
            continue;
        }

        if slots[offset % size] != b'?' && slots[offset % size] != color {
            return false;
        }

        slots[offset % size] = color;
    }
    true
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    input
        .lines()
        .map(|barcode| {
            (1..=barcode.len())
                .find(|&i| can_fit(barcode.as_bytes(), i))
                .unwrap_or(0)
        })
        .sum::<usize>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let barcode: String = input.lines().collect();
    let bytes = barcode.as_bytes();

    (1..=barcode.len())
        .find(|&i| can_fit(&bytes, i))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 4, 1, |i| part1(i).to_string());
    }

    #[test]
    fn part2_example() {
        check(2026, 4, 2, |i| part2(i).to_string());
    }
}
