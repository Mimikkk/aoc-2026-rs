//! Day 3: Foggy Forest
//! https://adventofcode.com/2026/day/3

use std::ops::Range;

fn pairs(xs: Range<usize>, ys: Range<usize>) -> impl Iterator<Item = (usize, usize)> + Clone {
    xs.flat_map(move |x| ys.clone().map(move |y| (x, y)))
}

fn count_squares(input: &str, can_rotate: bool) -> usize {
    let grid: Vec<Vec<char>> = input.trim().lines().map(|x| x.chars().collect()).collect();

    let n = grid.len();
    let m = grid[0].len();
    let max = usize::max(n, m);
    let is_tree = |x: usize, y: usize| x < n && y < m && grid[x][y] == '#';

    let max_rotation = if can_rotate { max } else { 1 };

    let mut result = 0;
    for (x, y) in pairs(0..n, 0..m).filter(|&(x, y)| is_tree(x, y)) {
        for (i, j) in pairs(1..max, 0..max_rotation) {
            if is_tree(x + i, y + j) && is_tree(x + i - j, y + j + i) && is_tree(x - j, y + i) {
                result += 1;
            }
        }
    }

    result
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    count_squares(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    count_squares(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 3, 1, |i| part1(i).to_string());
    }

    #[test]
    fn part2_example() {
        check(2026, 3, 2, |i| part2(i).to_string());
    }
}
