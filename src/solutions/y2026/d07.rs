//! Day 7: Lava Flows
//! https://adventofcode.com/2026/day/7

use std::{collections::HashMap, error::Error, num::ParseIntError, str::FromStr};

use fstrs::{f, println};

#[derive(Debug)]
enum Action {
    At(String, i32, i32),
    Offset(String, String, i32, i32),
    Between(String, String, String),
}

impl FromStr for Action {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(if s.contains("between") {
            let (node_id, between_ids) = s.split_once(" is between ").unwrap();
            let (a_id, b_id) = between_ids.split_once(" and ").unwrap();

            Action::Between(node_id.to_string(), a_id.to_string(), b_id.to_string())
        } else if s.contains("from") {
            let (node_id, s) = s.split_once(" is ").unwrap();
            let (s, from_id) = s.split_once(" from ").unwrap();
            let (x, y) = s.split_once(",").unwrap();

            Action::Offset(
                node_id.to_string(),
                from_id.to_string(),
                x.parse()?,
                y.parse()?,
            )
        } else {
            let (node_id, s) = s.split_once(" is at ").unwrap();
            let (x, y) = s.split_once(",").unwrap();

            Action::At(node_id.to_string(), x.parse()?, y.parse()?)
        })
    }
}

fn parse_actions(input: &str) -> Vec<Action> {
    input
        .lines()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap()
}

fn calc_coords(mut actions: Vec<Action>) -> HashMap<String, (i32, i32)> {
    let mut result = HashMap::<String, (i32, i32)>::new();
    while actions.len() > 0 {
        let mut next = Vec::new();
        let previous_len = actions.len();

        for action in actions {
            match action {
                Action::At(node_id, x, y) => {
                    result.insert(node_id, (x, y));
                }
                Action::Offset(node_id, from_id, ox, oy)
                    if let Some((x, y)) = result.get(&from_id) =>
                {
                    result.insert(node_id, (x + ox, y + oy));
                }
                Action::Between(node_id, a_id, b_id)
                    if let Some((ax, ay)) = result.get(&a_id)
                        && let Some((bx, by)) = result.get(&b_id) =>
                {
                    result.insert(node_id, ((ax + bx) / 2, (ay + by) / 2));
                }
                _ => {
                    next.push(action);
                }
            }
        }

        if previous_len == next.len() {
            break;
        }
        actions = next;
    }

    result
}

pub fn part1(input: &str) -> impl std::fmt::Display {
    let actions = parse_actions(input);
    let coords = calc_coords(actions);

    let (x, y) = coords.get("SHOVEL").unwrap();
    f!(x "," y)
}

#[derive(Clone, Default)]
struct Equation {
    coefficients: HashMap<usize, i128>,
    constant: i128,
}

impl Equation {
    fn add(&mut self, var: usize, coef: i128) {
        *self.coefficients.entry(var).or_default() += coef;
    }

    fn eliminate(&mut self, pivot: &Equation, var: usize) {
        let a = pivot.coefficients[&var];
        let b = self.coefficients[&var];

        for coef in self.coefficients.values_mut() {
            *coef *= a;
        }
        self.constant *= a;

        for (&other, &coefficients) in &pivot.coefficients {
            self.add(other, -b * coefficients);
        }
        self.constant -= b * pivot.constant;

        self.coefficients.retain(|_, coef| *coef != 0);
        self.normalize();
    }

    fn normalize(&mut self) {
        let divisor = self
            .coefficients
            .values()
            .fold(self.constant, |acc, &coef| gcd(acc, coef));

        if divisor > 1 {
            for coefficient in self.coefficients.values_mut() {
                *coefficient /= divisor;
            }
            self.constant /= divisor;
        }
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn id_of<'a>(ids: &mut HashMap<&'a str, usize>, name: &'a str) -> usize {
    let next = ids.len();
    *ids.entry(name).or_insert(next)
}

fn build_equations(actions: &[Action]) -> (HashMap<&str, usize>, [Vec<Equation>; 2]) {
    let mut ids = HashMap::new();
    let mut equations = [Vec::new(), Vec::new()];
    let mut id = |name| id_of(&mut ids, name);

    for action in actions {
        for (axis, axis_equations) in equations.iter_mut().enumerate() {
            let mut equation = Equation::default();

            match action {
                Action::At(node_id, x, y) => {
                    equation.add(id(node_id), 1);
                    equation.constant = [*x, *y][axis] as i128;
                }
                Action::Offset(node_id, from_id, ox, oy) => {
                    equation.add(id(node_id), 1);
                    equation.add(id(from_id), -1);
                    equation.constant = [*ox, *oy][axis] as i128;
                }
                Action::Between(node_id, a_id, b_id) => {
                    equation.add(id(node_id), 2);
                    equation.add(id(a_id), -1);
                    equation.add(id(b_id), -1);
                }
            }

            axis_equations.push(equation);
        }
    }

    (ids, equations)
}

fn solve_for(equations: Vec<Equation>, var: usize) -> Option<i128> {
    let mut pivots: HashMap<usize, Equation> = HashMap::new();

    for mut equation in equations {
        let known: Vec<usize> = equation
            .coefficients
            .keys()
            .copied()
            .filter(|v| pivots.contains_key(v))
            .collect();
        for v in known {
            equation.eliminate(&pivots[&v], v);
        }

        let Some(&pivot_var) = equation.coefficients.keys().next() else {
            assert_eq!(equation.constant, 0, "contradicting instructions");
            continue;
        };

        for other in pivots.values_mut() {
            if other.coefficients.contains_key(&pivot_var) {
                other.eliminate(&equation, pivot_var);
            }
        }
        pivots.insert(pivot_var, equation);
    }

    let equation = pivots.get(&var)?;
    if equation.coefficients.len() != 1 {
        return None;
    }

    let coef = equation.coefficients[&var];
    assert_eq!(equation.constant % coef, 0, "non-integer coordinate");
    Some(equation.constant / coef)
}

pub fn part2(input: &str) -> impl std::fmt::Display {
    let actions = parse_actions(input);
    let (ids, [xs, ys]) = build_equations(&actions);

    let target = ids["X"];
    let x = solve_for(xs, target).unwrap();
    let y = solve_for(ys, target).unwrap();
    f!(x "," y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examples::check;

    #[test]
    fn part1_example() {
        check(2026, 7, 1, |i| part1(i).to_string());
    }

    #[test]
    fn part2_example() {
        check(2026, 7, 2, |i| part2(i).to_string());
    }
}
