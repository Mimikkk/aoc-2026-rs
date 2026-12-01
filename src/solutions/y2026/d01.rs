//! Day 1: Dusty Shed
//! https://adventofcode.com/2026/day/1
// identify the three most common IDs in the list. For example:

use std::{cmp::Ordering, collections::HashMap};

type Compare<T> = fn(&T, &T) -> Ordering;

struct HeapOptions<T> {
    capacity: usize,
    compare: Compare<T>,
}

impl<T: Ord> Default for HeapOptions<T> {
    fn default() -> Self {
        Self {
            capacity: 0,
            compare: T::cmp,
        }
    }
}

struct Heap<T> {
    values: Vec<T>,
    compare: Compare<T>,
}

impl<T> Heap<T> {
    pub fn new(options: HeapOptions<T>) -> Self {
        Self {
            values: Vec::with_capacity(options.capacity),
            compare: options.compare,
        }
    }

    pub fn push(&mut self, item: T) {
        self.values.push(item);

        let mut i = self.values.len() - 1;

        while i > 0 {
            let parent = (i - 1) / 2;

            if !self.is_greater(i, parent) {
                break;
            }

            self.values.swap(i, parent);
            i = parent;
        }
    }

    pub fn peek(&self) -> Option<&T> {
        self.values.first()
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.values.is_empty() {
            return None;
        }
        let top = self.values.swap_remove(0);

        let mut i = 0;
        let len = self.values.len();

        while 2 * i + 1 < len {
            let (left, right) = (2 * i + 1, 2 * i + 2);

            let child = if right < len && self.is_greater(right, left) {
                right
            } else {
                left
            };

            if !self.is_greater(child, i) {
                break;
            }

            self.values.swap(i, child);
            i = child;
        }

        Some(top)
    }

    fn is_greater(&self, a: usize, b: usize) -> bool {
        (self.compare)(&self.values[a], &self.values[b]) == Ordering::Greater
    }
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut counts = HashMap::<i32, u32>::new();
    for id in input.lines() {
        *counts.entry(id.parse().unwrap()).or_default() += 1;
    }

    let mut heap = Heap::<(i32, u32)>::new(HeapOptions {
        capacity: counts.len(),
        compare: |a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)),
    });

    for entry in counts {
        heap.push(entry);
    }

    (0..3)
        .filter_map(|_| heap.pop())
        .map(|(id, _)| id)
        .product::<i32>()
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let mut counts = HashMap::<i32, u32>::new();
    for id in input.lines() {
        *counts.entry(id.parse().unwrap()).or_default() += 1;
    }

    let mut heap = Heap::<(i32, u32)>::new(HeapOptions {
        capacity: counts.len(),
        compare: |a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)).reverse(),
    });

    for entry in counts {
        heap.push(entry);
    }

    (0..3)
        .filter_map(|_| heap.pop())
        .map(|(id, _)| id)
        .product::<i32>()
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
