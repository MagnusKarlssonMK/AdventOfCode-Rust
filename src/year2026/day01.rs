//! # 2026 day 1 - Dusty Shed
//!
//! Straightforward; make a counter hashmap, sort by value and then pick out the first and last
//! three values.
//!
//! The puzzle description does not specify how to handle potential ties for third place, so it is
//! assumed that the input is constructed in a way that this doesn't happen, and the solver will
//! return an error if it does.
use crate::aoc_util::{error::AocError, hash::FastHashMap};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve()?;
    Ok((p1.to_string(), p2.to_string()))
}

struct InputData {
    ids: Vec<u16>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            ids: s
                .lines()
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve(&self) -> Result<(u64, u64), AocError> {
        let mut counts = FastHashMap::default();
        for id in &self.ids {
            *counts.entry(*id).or_insert(0u32) += 1;
        }
        let mut sorted_ids: Vec<_> = counts.into_iter().collect();
        sorted_ids.sort_unstable_by_key(|(_, c)| *c);
        let len = sorted_ids.len();
        let last_three = len
            .checked_sub(3)
            .and_then(|i| sorted_ids.get(i..))
            .ok_or(AocError::NoSolution)?;
        if let Some((_, c)) = sorted_ids.get(len.wrapping_sub(4))
            && *c == sorted_ids[len - 3].1
        {
            // Third place is tied
            return Err(AocError::NoSolution);
        }
        let first_three = sorted_ids.get(..3).ok_or(AocError::NoSolution)?;
        if let Some((_, c)) = sorted_ids.get(3)
            && *c == sorted_ids[2].1
        {
            // Third place is tied
            return Err(AocError::NoSolution);
        }
        Ok((
            last_three.iter().map(|(v, _)| u64::from(*v)).product(),
            first_three.iter().map(|(v, _)| u64::from(*v)).product(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn parts1_2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 186276);
        assert_eq!(p2, 193050)
    }

    #[test]
    fn parts1_2_custom_1() {
        // Exactly three unique id's in input
        let solution_data: InputData = "2\n5\n7\n2\n2\n7".parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 70);
        assert_eq!(p2, 70);
    }

    #[test]
    fn part1_third_place_is_tied() {
        let solution_data: InputData = "2\n5\n7\n2\n2\n7\n9".parse().unwrap();
        let err = solution_data.solve().unwrap_err();
        assert_eq!(err, AocError::NoSolution);
    }

    #[test]
    fn part2_third_place_is_tied() {
        let solution_data: InputData = "2\n5\n7\n2\n2\n7\n9\n5\n5".parse().unwrap();
        let err = solution_data.solve().unwrap_err();
        assert_eq!(err, AocError::NoSolution);
    }

    #[test]
    fn too_few_ids() {
        let solution_data: InputData = "2\n5\n2".parse().unwrap();
        let err = solution_data.solve().unwrap_err();
        assert_eq!(err, AocError::NoSolution);
    }
}
