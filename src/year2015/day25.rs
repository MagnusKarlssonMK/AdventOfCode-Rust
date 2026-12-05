//! # 2015 day 25 - Let It Snow
//!
//! The manual's code grid is filled one diagonal at a time from bottom-left to top-right; so
//! diagonal d holds (d, 1), (d-1, 2), ..., (1, d), and each cell takes the next code of the
//! sequence. The sequence starts at 20151125 and each successive code is the previous one times
//! 252533, modulo 33554393. Row and column therefore only decide where a cell sits in that order,
//! so a triangular number gives the cell's 0-based index, and a single modular exponentiation
//! produces its code.
use crate::aoc_util::{
    error::{AocError, OptionExt},
    math::mod_pow,
};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((solution_data.solve_part1().to_string(), "-".to_string()))
}

const START_CODE: u64 = 20151125;
const MULTIPLIER: u64 = 252533;
const DIVISOR: u64 = 33554393;

struct InputData {
    row: u64,
    col: u64,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (_, right) = s
            .trim_end_matches('.')
            .split_once("row ")
            .ctx("invalid input")?;
        let (row, col) = right.split_once(", column ").ctx("invalid input")?;
        Ok(Self {
            row: row.parse()?,
            col: col.parse()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> u64 {
        let n = self.row + self.col - 1;
        let triangle_row = (n * (n + 1)) / 2;
        let index = triangle_row - self.row;
        (START_CODE * mod_pow(MULTIPLIER, index, DIVISOR)) % DIVISOR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "To continue, please consult the code grid in the manual.  Enter the code at row 2, column 1.";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 31916031);
    }
}
