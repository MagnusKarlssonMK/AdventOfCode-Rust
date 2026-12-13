//! # 2026 day 7 - Lava Flows
//!
//! Part 1 alone is straightforward, since `SHOVEL` has a direct path to its location with regular
//! pathfinding. The `X` for part 2 however is hidden much deeper, and only exists on the right
//! hand side of the input, so regular pathfinding won't work.
//!
//! Instead this is solved by setting up the input as a set of linear equations, and then solve it
//! with Gauss-Jordan elimination of a sparse-row matrix. In short:
//!
//! * A is at P1           => A = P1             [ 1  0  0]   [P1]
//! * B is P2 from C       => B - C = P2      => [ 0  1 -1] = [P2]
//! * C is between A and B => 2*C - A - B = 0    [-1 -1  2]   [ 0]
//!
//! Note that the system is under-determined, as there are a few decoys in the input that can't be
//! located, but those can safely be ignored. The example input even has two of these; `G` and `H`
//! are only given a relative position to each other (actually on top of each other), but no other
//! relations to other nodes to be able to pinpoint their actual position.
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

impl Equation {
    /// Selects a pivot from the contained (non-zero) variables in lhs and normalizes it to 1.
    fn select_pivot_and_normalize(&mut self) -> Option<usize> {
        // Pivot: any variable left in the row. A row without variables is redundant / contradictory and thus skipped
        let (&pivot, &coef) = self.lhs.iter().min_by_key(|(k, _)| **k)?;

        // Normalize
        for v in self.lhs.values_mut().chain(self.rhs.values_mut()) {
            *v = *v / coef;
        }
        Some(pivot)
    }

    /// Eliminates `pivot` by subtracting from `other`. Assumes that `other` has been normalized
    /// around `pivot`.
    fn eliminate_pivot(&mut self, other: &Equation, pivot: usize) {
        if let Some(&f) = self.lhs.get(&pivot) {
            for (side, row_side) in [(&mut self.lhs, &other.lhs), (&mut self.rhs, &other.rhs)] {
                for (k, v) in row_side {
                    *side.entry(*k).or_insert(Frac::ZERO) -= f * *v;
                }
                side.retain(|_, v| !v.is_zero());
            }
        }
    }

    /// Calculates the resulting point in the right hand side using the index-to-point lookup in
    /// `points`, and returns the result as a string in the expected output format.
    fn evolve_rhs(&self, points: &[Point]) -> Option<String> {
        let (mut x, mut y) = (Frac::ZERO, Frac::ZERO);
        for (idx, mult) in &self.rhs {
            x += *mult * Frac::from(points[*idx].x);
            y += *mult * Frac::from(points[*idx].y);
        }
        match (x.to_integer(), y.to_integer()) {
            (Some(x), Some(y)) => Some(format!("{x},{y}")),
            _ => None,
        }
    }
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
        let mut point_ids: FastHashMap<Point, usize> = FastHashMap::default();
        let mut add_point = |p: Point| {
            if let Some(&id) = point_ids.get(&p) {
                id
            } else {
                let id = points.len();
                points.push(p);
                point_ids.insert(p, id);
                id
            }
        };
        let mut equations = Vec::new();
        for line in s.lines() {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                [n1, "is", "at", p] => {
                    let id1 = add_name(n1);
                    let point = add_point(p.parse()?);
                    let mut lhs = FastHashMap::default();
                    let mut rhs = FastHashMap::default();
                    lhs.insert(id1, Frac::ONE);
                    rhs.insert(point, Frac::ONE);
                    equations.push(Equation { lhs, rhs });
                }
                [n1, "is", p, "from", n2] => {
                    let id1 = add_name(n1);
                    let id2 = add_name(n2);
                    let point = add_point(p.parse()?);
                    let mut lhs = FastHashMap::default();
                    let mut rhs = FastHashMap::default();
                    lhs.extend([(id1, Frac::ONE), (id2, -Frac::ONE)]);
                    rhs.insert(point, Frac::ONE);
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

    /// Performs Gauss-Jordan elimination on the equations.
    fn reduce(&self) -> Vec<Equation> {
        let mut eq = self.equations.clone();
        // Sort to make sure all the "... is at..." comes first, since they are already solved.
        eq.sort_unstable_by_key(|x| x.lhs.len());
        for i in 0..eq.len() {
            let Some(pivot) = eq[i].select_pivot_and_normalize() else {
                continue;
            };

            // Clear the pivot from every other equation
            let (before, after) = eq.split_at_mut(i);
            let (pivot_row, after) = after.split_at_mut(1);
            for other in before.iter_mut().chain(after.iter_mut()) {
                other.eliminate_pivot(&pivot_row[0], pivot);
            }
        }
        eq
    }

    /// Finds the node `name` in the list of solved equations, evolves the right hand side and
    /// returns the resulting point as a string. Assumes that the equations have been reduced and
    /// left hand side normalized.
    fn locate(&self, eq: &[Equation], name: &str) -> Result<String, AocError> {
        let id = *self.name_ids.get(name).ok_or(AocError::NoSolution)?;
        // Fully solved only if the lhs of the row contains just this variable. Assumes that it has
        // been normalized to 1.
        let row = eq
            .iter()
            .find(|e| e.lhs.len() == 1 && e.lhs.contains_key(&id))
            .ok_or(AocError::NoSolution)?;
        row.evolve_rhs(&self.points)
            .ok_or_else(|| AocError::Invalid(format!("{name} is not at an integer location")))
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

    const TEST_CUSTOM_1: &str = "A is at 0,0
B is at 10,0
SHOVEL is at 1,1
X is between A and B";

    #[test]
    fn parts1_2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let eq = solution_data.reduce();
        assert_eq!(solution_data.locate(&eq, "SHOVEL").unwrap(), "10185,13797");
        assert_eq!(solution_data.locate(&eq, "X"), Err(AocError::NoSolution));
    }

    #[test]
    fn parts1_2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, "1,1");
        assert_eq!(p2, "5,0");
    }
}
