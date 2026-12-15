//! # 2026 day 3 - Foggy Forest
use crate::aoc_util::{error::AocError, grid::Grid, point::Point};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

struct InputData {
    forest: Grid<bool>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map_chars = |c: char| match c {
            '#' => Ok(true),
            '.' => Ok(false),
            _ => Err(AocError::Invalid(format!("invalid grid character: {c}"))),
        };
        Ok(Self {
            forest: Grid::parse_with(s, map_chars)?,
        })
    }
}

impl InputData {
    fn trees_in_row(&self, y: usize) -> Vec<Point> {
        let mut r = Vec::new();
        for i in y * self.forest.x_max..(y + 1) * self.forest.x_max {
            if self.forest.elements[i] {
                r.push(self.forest.get_point(i));
            }
        }
        r
    }

    #[inline]
    fn is_tree(&self, p: Point) -> bool {
        if let Some(v) = self.forest.get_ref(&p) {
            *v
        } else {
            false
        }
    }

    #[inline]
    fn is_square(&self, p1: Point, p2: Point) -> bool {
        let side = (p2 - p1).rotate_right();
        self.is_tree(p1 + side) && self.is_tree(p2 + side)
    }

    fn solve_part1(&self) -> usize {
        let mut squares = 0;
        for y in 0..self.forest.y_max - 1 {
            let row = self.trees_in_row(y);
            squares += row
                .iter()
                .enumerate()
                .flat_map(|(i, p1)| {
                    row.iter()
                        .skip(i + 1)
                        .filter(|&p2| self.is_square(*p1, *p2))
                })
                .count();
        }
        squares
    }

    fn solve_part2(&self) -> usize {
        let trees: Vec<_> = self
            .forest
            .enumerate_points_where(|&tree| tree)
            .map(|(p, _)| p)
            .collect();

        // Note: trees are row-major, so p2.y >= p1.y is guaranteed
        trees
            .iter()
            .enumerate()
            .flat_map(|(i, p1)| {
                trees
                    .iter()
                    .skip(i + 1)
                    .filter(|&p2| p2.x > p1.x && self.is_square(*p1, *p2))
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = ".#..#
.....
.....
.#..#
.....";

    const TEST_OFFICIAL_2: &str = "#..#
.##.
.##.
#..#";

    const TEST_OFFICIAL_3: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const TEST_OFFICIAL_4: &str = "#####
#####
#####
#####
#####";

    const TEST_OFFICIAL_5: &str = ".#...
....#
.....
#....
...#.";

    const TEST_OFFICIAL_6: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const TEST_OFFICIAL_7: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const TEST_OFFICIAL_8: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 1);
    }

    #[test]
    fn part1_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 2);
    }

    #[test]
    fn part1_official_3() {
        let solution_data: InputData = TEST_OFFICIAL_3.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 5);
    }

    #[test]
    fn part1_official_4() {
        let solution_data: InputData = TEST_OFFICIAL_4.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 30);
    }

    #[test]
    fn part2_official_5() {
        let solution_data: InputData = TEST_OFFICIAL_5.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 0);
        assert_eq!(solution_data.solve_part2(), 1);
    }

    #[test]
    fn part2_official_6() {
        let solution_data: InputData = TEST_OFFICIAL_6.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 6);
    }

    #[test]
    fn part2_official_7() {
        let solution_data: InputData = TEST_OFFICIAL_7.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 5);
    }

    #[test]
    fn part2_official_8() {
        let solution_data: InputData = TEST_OFFICIAL_8.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 196);
    }
}
