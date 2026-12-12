//! # 2026 day 8 - Word Pass
//!
//! It's obviously not adviced to actually try to emulate the steps required for part 2. Instead,
//! the good old triangle number formula to figure out which index from the seed ends up at a
//! certain position.
use crate::aoc_util::error::{AocError, OptionExt};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((solution_data.solve_part1(), solution_data.solve_part2()))
}

const P2_OFFSET: u64 = 100_000_000_000_000;

struct InputData {
    seed: Vec<char>,
    start: u64,
    length: u64,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let seed = lines
            .next()
            .ctx("seed missing")?
            .strip_prefix("Seed: ")
            .ctx("invalid seed")?
            .chars()
            .collect();
        let start = lines
            .next()
            .ctx("start missing")?
            .strip_prefix("Password start: ")
            .ctx("invalid start")?
            .parse()?;
        let length = lines
            .next()
            .ctx("length missing")?
            .strip_prefix("Password length: ")
            .ctx("invalid length")?
            .parse()?;
        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

impl InputData {
    fn password(&self, offset: u64) -> String {
        let start = self.start + offset - 1;
        let end = start + self.length;
        let seed_size = self.seed.len() as u64;
        (start..end)
            .map(|i| {
                let mut j = i;
                while j >= seed_size {
                    j -= seed_size;
                    let n = (1 + 8 * j).isqrt().div_ceil(2);
                    let total = n * (n - 1) / 2;
                    j = 2 * (n - 1) + total - j;
                }
                self.seed[j as usize]
            })
            .collect()
    }

    fn solve_part1(&self) -> String {
        self.password(0)
    }

    fn solve_part2(&self) -> String {
        self.password(P2_OFFSET)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), "dceacbed");
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), "edebcaac");
    }
}
