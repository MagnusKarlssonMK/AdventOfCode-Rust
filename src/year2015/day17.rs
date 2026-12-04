//! # 2015 day 17 - No Such Thing as Too Much
use crate::aoc_util::{error::AocError, iter::*};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve(TARGET_AMOUNT)?;
    Ok((p1.to_string(), p2.to_string()))
}

const TARGET_AMOUNT: u32 = 150;

struct InputData {
    containers: Vec<u32>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            containers: s
                .lines()
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve(&self, target: u32) -> Result<(u32, u32), AocError> {
        let mut sizes = Vec::new();
        for comb_count in 1..=self.containers.len() {
            for c in combinations(&self.containers, comb_count) {
                if c.iter().sum::<u32>() == target {
                    sizes.push(c.len() as u32);
                }
            }
        }
        let p1 = sizes.len() as u32;
        let smallest = sizes.iter().min().ok_or(AocError::NoSolution)?;
        let p2 = sizes.iter().filter(|v| *v == smallest).count() as u32;
        Ok((p1, p2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "20\n15\n10\n5\n5";

    #[test]
    fn parts1_2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let (p1, p2) = solution_data.solve(25).unwrap();
        assert_eq!(p1, 4);
        assert_eq!(p2, 3)
    }
}
