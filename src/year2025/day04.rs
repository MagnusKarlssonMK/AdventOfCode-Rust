//! # 2025 day 4 - Printing Department
//!
//! ## Part 1
//!
//! Iterate over the tiles containing paper (`@`) and for each, count how many of its up to 8
//! neighbors also contain paper. The answer is given by the total number of paper tiles being
//! surrounded by less than 4 other paper tiles.
//!
//! ## Part 2
//!
//! Despite initially looking like a game-of-life problem, it's actually not, since no nodes ever
//! grow back to contain paper. So there is actually no need to iterate in rounds as in the example
//! in the problem description. Instead, we can remove identified points immediately, and then add
//! its neighbors back to the queue for re-evaluation. So,
//!
//! * Start similar to part 1, but also create a copy of the map to keep track of current state as
//!   paper gets removed.
//! * When a point is identified to be cleared, update that point in the map and push all its
//!   neighbors containing paper to the back of the queue to be re-evaluated.
//! * Once the queue is empty, count the number of nodes in the map that still contain paper.
use crate::aoc_util::{error::AocError, grid::Grid, point::Point};
use std::{collections::VecDeque, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

#[derive(Clone, PartialEq)]
enum Tile {
    Paper,
    NotPaper,
}

struct InputData {
    paper_map: Grid<Tile>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map_char = |c: char| match c {
            '@' => Ok(Tile::Paper),
            '.' => Ok(Tile::NotPaper),
            _ => Err(AocError::Invalid(format!("invalid character: {c}"))),
        };
        let paper_map = Grid::parse_with(s, map_char)?;
        Ok(Self { paper_map })
    }
}

impl InputData {
    fn solve_part1(&self) -> usize {
        self.paper_map
            .enumerate_points_where(|c| *c == Tile::Paper)
            .filter(|(p, _)| {
                Point::NEIGHBORS_ALL
                    .iter()
                    .map(|d| *d + *p)
                    .filter(|n| self.paper_map.get_ref(n) == Some(&Tile::Paper))
                    .count()
                    < 4
            })
            .count()
    }

    fn solve_part2(&self) -> u32 {
        let mut total = 0;
        let mut paper_map = self.paper_map.clone();
        let mut queue: VecDeque<Point> = self
            .paper_map
            .enumerate_points_where(|c| *c == Tile::Paper)
            .map(|(p, _)| p)
            .collect();
        while let Some(p) = queue.pop_front() {
            if paper_map.get_ref(&p) != Some(&Tile::Paper) {
                // The point has already been cleared after this entry got added to the queue
                continue;
            }
            let mut paper_neighbors = [Point::ORIGIN; 8];
            let mut neighbor_count = 0;
            for neighbor in Point::NEIGHBORS_ALL.iter().map(|n| *n + p) {
                if let Some(c) = paper_map.get_ref(&neighbor)
                    && *c == Tile::Paper
                {
                    paper_neighbors[neighbor_count] = neighbor;
                    neighbor_count += 1;
                }
            }
            if neighbor_count < 4 {
                total += 1;
                paper_map.set_point(&p, Tile::NotPaper);
                queue.extend(&paper_neighbors[..neighbor_count]);
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 13);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 43);
    }

    #[test]
    fn parser_invalid_input() {
        for input in ["@#\n.@", "@@@\n@@", "@ @\n.@."] {
            assert!(matches!(
                input.parse::<InputData>(),
                Err(AocError::Invalid(_))
            ));
        }
    }
}
