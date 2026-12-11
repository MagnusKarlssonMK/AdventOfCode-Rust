//! # 2015 day 24 - It Hangs in the Balance
//!
//! The weights must be divided into three groups of equal total for part 1, four for part 2, and
//! the answer is the product (the 'quantum entanglement') of the first group. That group is judged
//! by how few packages it holds before its product is even looked at, so `get_first_qe()` walks
//! first-group sizes upward and stops at the first size that yields a usable group.
use crate::aoc_util::{error::AocError, hash::FastHashSet, iter::*};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1()?.to_string(),
        solution_data.solve_part2()?.to_string(),
    ))
}

struct InputData {
    weights: Vec<u64>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            weights: s
                .lines()
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

fn can_split(pool: &[u64], groups: usize, group_size: u64) -> bool {
    if groups == 0 {
        return pool.is_empty();
    }
    let mut remaining = pool.to_vec();
    remaining.sort_unstable_by_key(|&x| std::cmp::Reverse(x));
    if remaining.first().is_some_and(|&v| v > group_size) {
        return false;
    }
    let mut caps = vec![group_size; groups];
    fill(&remaining, &mut caps, 0)
}

fn fill(remaining: &[u64], caps: &mut [u64], index: usize) -> bool {
    if index == remaining.len() {
        return caps.iter().all(|&c| c == 0);
    }
    let mut tried = FastHashSet::default();
    for slot in 0..caps.len() {
        if caps[slot] < remaining[index] || tried.contains(&caps[slot]) {
            continue;
        }
        tried.insert(caps[slot]);
        caps[slot] -= remaining[index];
        if fill(remaining, caps, index + 1) {
            return true;
        }
        caps[slot] += remaining[index];
    }
    false
}

impl InputData {
    fn first_qe(&self, groups: usize) -> Result<u64, AocError> {
        let total_weight: u64 = self.weights.iter().sum();
        if !total_weight.is_multiple_of(groups as u64) {
            return Err(AocError::NoSolution);
        }
        let group_size = total_weight / groups as u64;
        let mut lightest = self.weights.clone();
        lightest.sort_unstable();
        let mut cheapest = 0;
        for count in 1..=self.weights.len() {
            // Once even the lightest `count` weights overshoot the group size, no combination of
            // that size or any larger one can reach it, and there is no reason to keep looking.
            cheapest += lightest[count - 1];
            if cheapest > group_size {
                break;
            }
            let mut best_qe = None;
            for comb in combinations(&self.weights, count) {
                if comb.iter().sum::<u64>() != group_size {
                    continue;
                }
                let mut rest = self.weights.clone();
                for &v in &comb {
                    if let Some(pos) = rest.iter().position(|&x| x == v) {
                        rest.swap_remove(pos);
                    }
                }
                if can_split(&rest, groups - 1, group_size) {
                    let qe = comb.iter().product();
                    best_qe = Some(best_qe.map_or(qe, |best: u64| best.min(qe)));
                }
            }
            if let Some(v) = best_qe {
                return Ok(v);
            }
        }
        Err(AocError::NoSolution)
    }

    fn solve_part1(&self) -> Result<u64, AocError> {
        self.first_qe(3)
    }

    fn solve_part2(&self) -> Result<u64, AocError> {
        self.first_qe(4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "1
2
3
4
5
7
8
9
10
11";

    const TEST_CUSTOM_1: &str = "3
4
4
6
7
8
9
9
10";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 99);
    }

    #[test]
    fn part1_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 216);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 44);
    }

    #[test]
    fn part2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), Err(AocError::NoSolution));
    }

    #[test]
    fn parser_invalid_input() {
        assert!("1\nx\n3".parse::<InputData>().is_err());
    }
}
