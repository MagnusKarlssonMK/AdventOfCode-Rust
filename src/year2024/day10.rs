//! # 2024 day 10 - Hoof It
//!
//! Solves both parts in one go by using BFS to find trails, but with the simplification that there
//! is no need to keep track of previously visited nodes. Since the only valid neighbors have a
//! value of +1, all paths generated during the traversal are guaranteed to be unique. Thus the
//! answer to part 2 is given by the number of times the number 9 is found, and the answer to
//! part 1 by throwing all the points found for each trailhead into a hashset and then calculating
//! its length.
use crate::aoc_util::{error::*, grid::Grid, hash::FastHashSet, point::Point};
use std::{collections::VecDeque, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data = InputData::from_str(input)?;
    let (p1, p2) = solution_data.solve();
    Ok((p1.to_string(), p2.to_string()))
}

struct InputData {
    map: Grid<u8>,
    trailheads: Vec<Point>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map_char = |c: char| {
            c.to_digit(10)
                .map(|d| d as u8)
                .ok_or(AocError::Invalid(c.to_string()))
        };
        let map = Grid::parse_with(s, map_char)?;
        let trailheads = map
            .enumerate_points_where(|v| *v == 0)
            .map(|(p, _)| p)
            .collect();
        Ok(Self { map, trailheads })
    }
}

impl InputData {
    fn solve(&self) -> (usize, usize) {
        let mut totalscore = 0;
        let mut totalrating = 0;
        for head in &self.trailheads {
            let mut peaks = FastHashSet::default();
            let mut queue: VecDeque<_> = VecDeque::from([(*head, 0)]);
            while let Some((current, value)) = queue.pop_front() {
                if value == 9 {
                    peaks.insert(current);
                    totalrating += 1;
                } else {
                    for neighbor in Point::NEIGHBORS_STRAIGHT.map(|dir| dir + current) {
                        if let Some(&neighbor_val) = self.map.get_ref(&neighbor)
                            && neighbor_val == value + 1
                        {
                            queue.push_back((neighbor, neighbor_val));
                        }
                    }
                }
            }

            totalscore += peaks.len();
        }
        (totalscore, totalrating)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "0123
1234
8765
9876";

    const TEST_OFFICIAL_2: &str = "89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let (p1, _) = solution_data.solve();
        assert_eq!(p1, 1);
    }

    #[test]
    fn parts1_2_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        let (p1, p2) = solution_data.solve();
        assert_eq!(p1, 36);
        assert_eq!(p2, 81);
    }
}
