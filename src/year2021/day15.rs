//! # 2021 day 15 - Chiton
//!
//! Pretty much a standard A* solution, with the only complication of dealing with the expanded map
//! in part 2.
use crate::aoc_util::{error::AocError, grid::Grid, point::Point};
use std::{collections::BinaryHeap, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.lowest_risk(1)?.to_string(),
        solution_data.lowest_risk(PART2_SCALE)?.to_string(),
    ))
}

const PART2_SCALE: usize = 5;

#[derive(Clone, Copy, Debug)]
struct State {
    heuristic: usize,
    risk: usize,
    point: Point,
}

/// Equality follows the heap priority only; `point` is deliberately not part of it, so this stays
/// consistent with [`Ord::cmp`].
impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.heuristic == other.heuristic && self.risk == other.risk
    }
}

impl Eq for State {}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .heuristic
            .cmp(&self.heuristic)
            .then_with(|| other.risk.cmp(&self.risk))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

struct InputData {
    cave: Grid<u8>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map_char = |c: char| {
            c.to_digit(10)
                .map(|d| d as u8)
                .ok_or_else(|| AocError::Invalid(format!("invalid height: {c:?}")))
        };
        let cave = Grid::parse_with(s, map_char)?;
        Ok(Self { cave })
    }
}

impl InputData {
    /// Returns the risk at `p` in a cave repeated `scale` times in each direction. With `scale == 1`
    /// this is just the original cave value, since both tile offsets are zero.
    fn risk_at(&self, p: &Point, scale: usize) -> Option<u8> {
        if self.cave.x_max == 0 || self.cave.y_max == 0 {
            return None;
        }
        let x_max = self.cave.x_max as i32;
        let y_max = self.cave.y_max as i32;
        let scale_i = scale as i32;
        let x_tile = p.x / x_max;
        let y_tile = p.y / y_max;
        if x_tile >= scale_i || y_tile >= scale_i {
            return None;
        }
        let base = *self.cave.get_ref(&Point::new(p.x % x_max, p.y % y_max))?;
        let result = base + x_tile as u8 + y_tile as u8;
        Some(1 + ((result - 1) % 9))
    }

    fn lowest_risk(&self, scale: usize) -> Result<usize, AocError> {
        let width = self.cave.x_max * scale;
        let height = self.cave.y_max * scale;
        let start = Point::ORIGIN;
        let end = Point::new(width as i32 - 1, height as i32 - 1);
        let mut seen = Grid::new(width, height, &false);
        let mut queue = BinaryHeap::from([State {
            heuristic: start.manhattan(&end),
            risk: 0usize,
            point: start,
        }]);
        while let Some(state) = queue.pop() {
            if state.point == end {
                return Ok(state.risk);
            }
            if let Some(s) = seen.get_ref(&state.point)
                && *s
            {
                continue;
            }
            seen.set_point(&state.point, true);
            for neighbor in Point::NEIGHBORS_STRAIGHT
                .into_iter()
                .map(|d| state.point + d)
            {
                if let Some(s) = seen.get_ref(&neighbor)
                    && *s
                {
                    continue;
                }
                if let Some(r) = self.risk_at(&neighbor, scale) {
                    let new_risk = state.risk + r as usize;
                    queue.push(State {
                        heuristic: new_risk + neighbor.manhattan(&end),
                        risk: new_risk,
                        point: neighbor,
                    });
                }
            }
        }
        Err(AocError::NoSolution)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.lowest_risk(1), Ok(40));
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.lowest_risk(PART2_SCALE), Ok(315));
    }

    #[test]
    fn parser_invalid_input() {
        for input in ["11\n1a", "11\n1"] {
            assert!(
                input.parse::<InputData>().is_err(),
                "expected error for {input:?}"
            );
        }
    }

    #[test]
    fn state_order_matches_equality() {
        let a = State {
            heuristic: 3,
            risk: 2,
            point: Point::ORIGIN,
        };
        let b = State {
            heuristic: 3,
            risk: 2,
            point: Point::new(1, 0),
        };
        assert_eq!(a.cmp(&b), std::cmp::Ordering::Equal);
        assert_eq!(a, b);
    }
}
