//! # 2026 day 7 - Lava Flows
//!
//! Part 1 alone is straightforward, since `SHOVEL` has a direct path to its location with regular
//! pathfinding. The `X` for part 2 however is hidden much deeper, and only exists on the righthand
//! side of the input, so regular pathfinding won't work.
//!
//! Instead this is solved by setting up the input as a set of linear equations, and then solve it
//! with Gauss-Jordan elimination of a sparse-row matrix. In short:
//!
//! * A is at P1           => A = P1             [ 1  0  0]   [P1]
//! * B is P2 from C       => B - C = P2      => [ 0  1 -1] = [P2]
//! * C is between A and B => 2*C - A - B = 0    [-1 -1  2]   [ 0]
//!
//! Note that the system is under-determined, as there are a few decoys in the input that can't be
//! located, but those can safely be ignored.
use crate::aoc_util::{error::AocError, frac::*, hash::FastHashMap, point::Point};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve()?;
    Ok((p1, p2))
}

#[derive(Clone, Debug)]
struct Equation {
    lhs: FastHashMap<usize, Frac>, // name id, multiplier
    rhs: FastHashMap<usize, Frac>, // point index, multiplier
}

struct InputData {
    equations: Vec<Equation>,
    name_ids: FastHashMap<String, usize>,
    points: Vec<Point>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut name_ids = FastHashMap::default();
        let mut points = Vec::new();
        let mut add_name = |name: &str| {
            if let Some(id) = name_ids.get(name) {
                *id
            } else {
                let id = name_ids.len();
                name_ids.insert(name.to_string(), id);
                id
            }
        };
        let mut add_point = |p: &Point| {
            if let Some(idx) = points.iter().position(|x| x == p) {
                idx
            } else {
                let id = points.len();
                points.push(*p);
                id
            }
        };
        let mut equations = Vec::new();
        for line in s.lines() {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [n1, "is", "at", p] => {
                    let id1 = add_name(n1);
                    let point = add_point(&p.parse()?);
                    let mut lhs = FastHashMap::default();
                    let mut rhs = FastHashMap::default();
                    lhs.insert(id1, Frac::from(1));
                    rhs.insert(point, Frac::from(1));
                    equations.push(Equation { lhs, rhs });
                }
                [n1, "is", p, "from", n2] => {
                    let id1 = add_name(n1);
                    let id2 = add_name(n2);
                    let point = add_point(&p.parse()?);
                    let mut lhs = FastHashMap::default();
                    let mut rhs = FastHashMap::default();
                    lhs.extend([(id1, Frac::from(1)), (id2, Frac::from(-1))]);
                    rhs.insert(point, Frac::from(1));
                    equations.push(Equation { lhs, rhs });
                }
                [n1, "is", "between", n2, "and", n3] => {
                    let id1 = add_name(n1);
                    let id2 = add_name(n2);
                    let id3 = add_name(n3);
                    let mut lhs = FastHashMap::default();
                    lhs.extend([
                        (id1, Frac::from(2)),
                        (id2, Frac::from(-1)),
                        (id3, Frac::from(-1)),
                    ]);
                    equations.push(Equation {
                        lhs,
                        rhs: FastHashMap::default(),
                    });
                }
                _ => {
                    return Err(AocError::Invalid(format!("invalid location: {line}")));
                }
            }
        }
        Ok(Self {
            equations,
            name_ids,
            points,
        })
    }
}

impl InputData {
    fn solve(&self) -> Result<(String, String), AocError> {
        let eq = self.reduce();
        let p1 = self.locate(&eq, "SHOVEL")?;
        let p2 = self.locate(&eq, "X")?;
        Ok((p1, p2))
    }

    fn reduce(&self) -> Vec<Equation> {
        let mut eq = self.equations.clone();
        eq.sort_unstable_by_key(|x| x.lhs.len()); // Make sure all the "... is at..." comes first.
        for i in 0..eq.len() {
            // Pivot: any variable left in the row. A row without variables is redundant / contradictory and thus skipped
            let Some((&pivot, &coef)) = eq[i].lhs.iter().min_by_key(|(k, _)| **k) else {
                continue;
            };

            // Normalize
            let Equation { lhs, rhs } = &mut eq[i];
            for v in lhs.values_mut().chain(rhs.values_mut()) {
                *v = *v / coef;
            }
            let row = eq[i].clone();

            // Clear the pivot from every other equation
            for (j, other) in eq.iter_mut().enumerate() {
                if i == j {
                    continue;
                }
                let Some(&f) = other.lhs.get(&pivot) else {
                    continue;
                };
                for (side, row_side) in [(&mut other.lhs, &row.lhs), (&mut other.rhs, &row.rhs)] {
                    for (k, v) in row_side {
                        *side.entry(*k).or_insert(Frac::ZERO) -= f * *v;
                    }
                    side.retain(|_, v| !v.is_zero());
                }
            }
        }
        eq
    }

    fn locate(&self, eq: &[Equation], name: &str) -> Result<String, AocError> {
        let id = *self.name_ids.get(name).ok_or(AocError::NoSolution)?;
        // Fully solved only if tthe row contains just this variable
        let row = eq
            .iter()
            .find(|e| e.lhs.len() == 1 && e.lhs.contains_key(&id))
            .ok_or(AocError::NoSolution)?;
        let (mut x, mut y) = (Frac::ZERO, Frac::ZERO);
        for (idx, mult) in &row.rhs {
            x += *mult * Frac::from(self.points[*idx].x);
            y += *mult * Frac::from(self.points[*idx].y);
        }
        match (x.to_integer(), y.to_integer()) {
            (Some(x), Some(y)) => Ok(format!("{x},{y}")),
            _ => Err(AocError::Invalid(format!(
                "{name} is not at an integer location: {x}, {y}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let eq = solution_data.reduce();
        assert_eq!(solution_data.locate(&eq, "SHOVEL").unwrap(), "10185,13797");
        assert_eq!(solution_data.locate(&eq, "X"), Err(AocError::NoSolution));
    }
}
