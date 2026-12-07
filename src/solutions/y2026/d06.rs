//! Day 6: Obscured Airfield
//! https://adventofcode.com/2026/day/6

use std::collections::{HashMap, HashSet};

use fstrs::f;

fn parse_connections(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut result: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in input.lines() {
        let (a, b) = line.split_once('-').unwrap();

        let source = a.parse().unwrap();
        let destinations = b.split(',').map(|s| s.parse().unwrap());

        for destination in destinations {
            result.entry(destination).or_default().push(source);
            result.entry(source).or_default().push(destination);
        }
    }

    result
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let connections = parse_connections(input);

    let count = connections.len();
    let starts = connections.iter().filter(|x| x.1.len() == 4);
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

fn build_coords(connections: &HashMap<usize, Vec<usize>>) -> HashMap<usize, (isize, isize)> {
    let n = connections.len().isqrt();
    let mut result: HashMap<usize, (isize, isize)> = HashMap::new();
    let mut grid = vec![vec![0usize; n]; n];

    let (&corner, corner_neighbors) = connections
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .unwrap();

    grid[0][0] = corner;
    grid[0][1] = corner_neighbors[0];
    result.insert(corner, (0, 0));
    result.insert(corner_neighbors[0], (0, 1));

    for j in 1..(n - 1) {
        let current = grid[0][j];
        let next = connections[&current]
            .iter()
            .copied()
            .find(|cand| !result.contains_key(cand) && connections[cand].len() <= 3)
            .unwrap();

        grid[0][j + 1] = next;
        result.insert(next, (0, j as isize + 1));
    }

    for i in 1..n {
        for j in 0..n {
            let above = grid[i - 1][j];
            let downunder = connections[&above]
                .iter()
                .copied()
                .find(|cand| !result.contains_key(cand))
                .unwrap();

            grid[i][j] = downunder;
            result.insert(downunder, (i as isize, j as isize));
        }
    }

    result
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let connections = parse_connections(input);
    let coords = build_coords(&connections);

    let (r1, c1) = coords[&1];
    let (r2, c2) = coords[&2];
    let (r3, c3) = coords[&3];

    let ((x1, y1), (x2, y2), (x3, y3), target) = if connections.contains_key(&2026) {
        ((47, 30), (29, 59), (56, 35), 2026)
    } else {
        ((11, 20), (10, 22), (12, 20), 7)
    };

    let (dr2, dc2) = (r2 - r1, c2 - c1);
    let (dr3, dc3) = (r3 - r1, c3 - c1);
    let (dx2, dy2) = (x2 - x1, y2 - y1);
    let (dx3, dy3) = (x3 - x1, y3 - y1);

    let det = dr2 * dc3 - dc2 * dr3;

    let ux = (dx2 * dc3 - dc2 * dx3) / det;
    let vx = (dr2 * dx3 - dx2 * dr3) / det;
    let uy = (dy2 * dc3 - dc2 * dy3) / det;
    let vy = (dr2 * dy3 - dy2 * dr3) / det;

    let (rt, ct) = coords[&target];
    let x = x1 + (rt - r1) * ux + (ct - c1) * vx;
    let y = y1 + (rt - r1) * uy + (ct - c1) * vy;

    f!("{x},{y}")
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
    fn part2_example() {
        check(2026, 6, 2, |i| part2(i).to_string());
    }
}
