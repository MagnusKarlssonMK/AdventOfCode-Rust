//! # 2015 day 16 - Aunt Sue
//!
//! Simply validate each Sue against the specified amounts, and look for the one where the listed
//! amounts all matches exactly. It is assumed that there is only one match, so we stop the search
//! at the first one found. Should there be no match at all, `AocError::NoSolution` is returned.
//!
//! The only difference for part 2 is that some items have "greater than" or "less than" checks
//! instead of equality.
use crate::aoc_util::error::AocError;
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1()?.to_string(),
        solution_data.solve_part2()?.to_string(),
    ))
}

enum SueItems {
    Children(u8),
    Cats(u8),
    Samoyeds(u8),
    Pomeranians(u8),
    Akitas(u8),
    Vizslas(u8),
    Goldfish(u8),
    Trees(u8),
    Cars(u8),
    Perfumes(u8),
}

impl FromStr for SueItems {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (item, nbr) = s
            .split_once(": ")
            .ok_or_else(|| AocError::Invalid(format!("invalid item: {s}")))?;
        let nbr = nbr.parse()?;
        match item {
            "children" => Ok(Self::Children(nbr)),
            "cats" => Ok(Self::Cats(nbr)),
            "samoyeds" => Ok(Self::Samoyeds(nbr)),
            "pomeranians" => Ok(Self::Pomeranians(nbr)),
            "akitas" => Ok(Self::Akitas(nbr)),
            "vizslas" => Ok(Self::Vizslas(nbr)),
            "goldfish" => Ok(Self::Goldfish(nbr)),
            "trees" => Ok(Self::Trees(nbr)),
            "cars" => Ok(Self::Cars(nbr)),
            "perfumes" => Ok(Self::Perfumes(nbr)),
            _ => Err(AocError::Invalid(format!("invalid item: {s}"))),
        }
    }
}

fn matches_part1(items: &[SueItems]) -> bool {
    items.iter().all(|item| match item {
        SueItems::Children(v) => *v == 3,
        SueItems::Cats(v) => *v == 7,
        SueItems::Samoyeds(v) => *v == 2,
        SueItems::Pomeranians(v) => *v == 3,
        SueItems::Akitas(v) => *v == 0,
        SueItems::Vizslas(v) => *v == 0,
        SueItems::Goldfish(v) => *v == 5,
        SueItems::Trees(v) => *v == 3,
        SueItems::Cars(v) => *v == 2,
        SueItems::Perfumes(v) => *v == 1,
    })
}

fn matches_part2(items: &[SueItems]) -> bool {
    items.iter().all(|item| match item {
        SueItems::Children(v) => *v == 3,
        SueItems::Cats(v) => *v > 7,
        SueItems::Samoyeds(v) => *v == 2,
        SueItems::Pomeranians(v) => *v < 3,
        SueItems::Akitas(v) => *v == 0,
        SueItems::Vizslas(v) => *v == 0,
        SueItems::Goldfish(v) => *v < 5,
        SueItems::Trees(v) => *v > 3,
        SueItems::Cars(v) => *v == 2,
        SueItems::Perfumes(v) => *v == 1,
    })
}

struct InputData {
    item_lists: Vec<Vec<SueItems>>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_line(s: &str) -> Result<Vec<SueItems>, AocError> {
            let (sue, items) = s
                .split_once(": ")
                .ok_or_else(|| AocError::Invalid(format!("invalid line: {s}")))?;
            if !sue.starts_with("Sue ") {
                return Err(AocError::Invalid(format!("invalid line: {s}")));
            }
            items
                .split(", ")
                .map(|item| item.parse())
                .collect::<Result<_, _>>()
        }
        Ok(Self {
            item_lists: s.lines().map(parse_line).collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> Result<usize, AocError> {
        // Sue input list is 1-indexed but we store it 0-indexed -> we need to add +1 to the answer
        Ok(1 + self
            .item_lists
            .iter()
            .position(|items| matches_part1(items))
            .ok_or(AocError::NoSolution)?)
    }

    fn solve_part2(&self) -> Result<usize, AocError> {
        // Sue input list is 1-indexed but we store it 0-indexed -> we need to add +1 to the answer
        Ok(1 + self
            .item_lists
            .iter()
            .position(|items| matches_part2(items))
            .ok_or(AocError::NoSolution)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CUSTOM_1: &str = "Sue 1: children: 3, cats: 7, samoyeds: 2, pomeranians: 3, akitas: 0, vizslas: 0, goldfish: 5, trees: 3, cars: 2, perfumes: 1
Sue 2: children: 3, cats: 8, samoyeds: 2, pomeranians: 2, akitas: 0, vizslas: 0, goldfish: 4, trees: 4, cars: 2, perfumes: 1";

    const TEST_CUSTOM_2: &str = "Sue 1: cats: 7, children: 9
Sue 2: trees: 4, cars: 9
Sue 3: cats: 7
Sue 4: children: 3, trees: 4
Sue 5: cats: 7
Sue 6: children: 3, trees: 4";

    const TEST_CUSTOM_3: &str = "Sue 1: children: 9
Sue 2: cars: 9";

    #[test]
    fn part1_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 1);
    }

    #[test]
    fn part1_custom_2() {
        let solution_data: InputData = TEST_CUSTOM_2.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 3);
    }

    #[test]
    fn part1_custom_3() {
        let solution_data: InputData = TEST_CUSTOM_3.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), Err(AocError::NoSolution));
    }

    #[test]
    fn part2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 2);
    }

    #[test]
    fn part2_custom_2() {
        let solution_data: InputData = TEST_CUSTOM_2.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 4);
    }

    #[test]
    fn part2_custom_3() {
        let solution_data: InputData = TEST_CUSTOM_3.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), Err(AocError::NoSolution));
    }
}
