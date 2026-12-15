//! # 2015 day 18 - Like a GIF For Your Yard
//!
//! Pretty much a standard Conway's Game of Life, with the small twist in part 2 with the corners
//! being stuck in the `on` state.
use crate::aoc_util::{error::AocError, grid::Grid, point::Point};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

const NBR_STEPS: usize = 100;

struct InputData {
    grid: Grid<bool>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map_char = |c: char| match c {
            '#' => Ok(true),
            '.' => Ok(false),
            _ => Err(AocError::Invalid(format!("invalid grid character: {c}"))),
        };
        Ok(Self {
            grid: Grid::parse_with(s, map_char)?,
        })
    }
}

impl Grid<bool> {
    #[inline]
    fn corners_on(&mut self) {
        self.set_point(&Point::new(0, 0), true);
        self.set_point(&Point::new(0, self.y_max as i32 - 1), true);
        self.set_point(&Point::new(self.x_max as i32 - 1, 0), true);
        self.set_point(
            &Point::new(self.x_max as i32 - 1, self.y_max as i32 - 1),
            true,
        );
    }
}

impl InputData {
    fn take_steps(&self, steps: usize, corners_locked: bool) -> usize {
        let mut lights = self.grid.clone();
        if corners_locked {
            lights.corners_on();
        }
        let mut buffer = lights.clone();
        for _ in 0..steps {
            for (p, v) in lights.enumerate_points() {
                let neighbors = Point::NEIGHBORS_ALL
                    .iter()
                    .map(|d| *d + p)
                    .filter(|n| lights.get_ref(n) == Some(&true))
                    .count();
                let new_val = matches!((*v, neighbors), (true, 2..=3) | (false, 3));
                buffer.set_point(&p, new_val);
            }
            if corners_locked {
                buffer.corners_on();
            }
            std::mem::swap(&mut lights, &mut buffer);
        }
        lights.elements.into_iter().filter(|state| *state).count()
    }

    fn solve_part1(&self) -> usize {
        self.take_steps(NBR_STEPS, false)
    }

    fn solve_part2(&self) -> usize {
        self.take_steps(NBR_STEPS, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = ".#.#.#
...##.
#....#
..#...
#.#..#
####..";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.take_steps(4, false), 4);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.take_steps(5, true), 17);
    }

    #[test]
    fn parser_invalid_input() {
        for input in ["#\nX", "#\n##"] {
            assert!(
                input.parse::<InputData>().is_err(),
                "expected error for {input:?}"
            );
        }
    }
}
