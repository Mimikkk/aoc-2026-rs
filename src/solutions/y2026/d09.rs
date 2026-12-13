//! Day 9: Peaceful Parlor
//! https://adventofcode.com/2026/day/9

use std::str::FromStr;

use fstrs::println;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomToRight,
    BottomToLeft,
    TopToRight,
    TopToLeft,
}

fn cost_of(value: &Tile) -> usize {
    match value {
        Tile::Horizontal => 3,
        Tile::Obstruction => 0,
        Tile::Damaged => 0,
        Tile::Vertical => 2,
        Tile::BottomToRight => 5,
        Tile::BottomToLeft => 7,
        Tile::TopToRight => 11,
        Tile::TopToLeft => 13,
    }
}

fn tile_of(c: &char) -> Tile {
    match c {
        '#' => Tile::Obstruction,
        '.' => Tile::Damaged,
        '|' => Tile::Vertical,
        '-' => Tile::Horizontal,
        'F' => Tile::BottomToRight,
        '7' => Tile::BottomToLeft,
        'L' => Tile::TopToRight,
        'J' => Tile::TopToLeft,
        _ => panic!(),
    }
}

#[derive(Debug)]
struct Grid {
    tiles: Vec<Vec<Tile>>,
    n: usize,
    m: usize,
}

impl FromStr for Grid {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tiles: Vec<Vec<Tile>> = s
            .trim()
            .lines()
            .map(|line| line.chars().map(|c| tile_of(&c)).collect())
            .collect();

        let n = tiles.len();
        let m = tiles[0].len();

        Ok(Grid { tiles, n, m })
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Top,
    Bottom,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Top,
        Direction::Bottom,
        Direction::Left,
        Direction::Right,
    ];

    fn opposite(self) -> Direction {
        match self {
            Direction::Top => Direction::Bottom,
            Direction::Bottom => Direction::Top,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn offset(self) -> (isize, isize) {
        match self {
            Direction::Top => (-1, 0),
            Direction::Bottom => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }
}

fn connects(tile: Tile, direction: Direction) -> bool {
    use Direction::*;

    match tile {
        Tile::Obstruction | Tile::Damaged => false,
        Tile::Vertical => matches!(direction, Top | Bottom),
        Tile::Horizontal => matches!(direction, Left | Right),
        Tile::BottomToRight => matches!(direction, Bottom | Right),
        Tile::BottomToLeft => matches!(direction, Bottom | Left),
        Tile::TopToRight => matches!(direction, Top | Right),
        Tile::TopToLeft => matches!(direction, Top | Left),
    }
}

fn neighbour_of(grid: &Grid, i: usize, j: usize, direction: Direction) -> Option<Tile> {
    let (di, dj) = direction.offset();
    let i = i.checked_add_signed(di)?;
    let j = j.checked_add_signed(dj)?;

    grid.tiles.get(i)?.get(j).copied()
}

fn is_trace_possible_at(grid: &Grid, i: usize, j: usize, tile: Tile) -> bool {
    Direction::ALL.into_iter().all(|direction| {
        let neighbour = neighbour_of(grid, i, j, direction);
        let neighbour_reaches_back = |n: Tile| connects(n, direction.opposite());

        if connects(tile, direction) {
            match neighbour {
                None => false,
                Some(Tile::Damaged) => true,
                Some(n) => neighbour_reaches_back(n),
            }
        } else {
            neighbour.is_none_or(|n| !neighbour_reaches_back(n))
        }
    })
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let mut grid = input.parse::<Grid>().unwrap();

    let possible_traces = [
        Tile::BottomToLeft,
        Tile::BottomToRight,
        Tile::Horizontal,
        Tile::Vertical,
        Tile::TopToLeft,
        Tile::TopToRight,
    ];

    loop {
        let mut has_change = false;

        let mut positons = Vec::new();
        for i in 0..grid.n {
            for j in 0..grid.m {
                let tile = grid.tiles[i][j];

                if tile == Tile::Damaged {
                    positons.push((i, j));
                }
            }
        }

        for (i, j) in positons {
            let possible_states = possible_traces
                .iter()
                .filter(|tile| is_trace_possible_at(&grid, i, j, **tile))
                .collect::<Vec<_>>();

            if possible_states.len() != 1 {
                continue;
            }

            let state = possible_states[0];
            grid.tiles[i][j] = *state;

            has_change = true;
        }

        if !has_change {
            break;
        };
    }

    let mut total = 0;
    for i in 0..grid.n {
        for j in 0..grid.m {
            total += cost_of(&grid.tiles[i][j]) * (1 + i + 1000 * j);
        }
    }
    total
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    "todo"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 9, 1, |i| part1(i).to_string());
    }

    #[test]
    #[ignore = "part 2 not unlocked yet - rerun `aoc add` after solving part 1"]
    fn part2_example() {
        check(2026, 9, 2, |i| part2(i).to_string());
    }
}
