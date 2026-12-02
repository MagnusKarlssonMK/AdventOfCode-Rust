//! # 2026 day 2 - Fulminating Farmland
use crate::aoc_util::error::AocError;
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

const NBR_COLORS: u8 = 6;

struct InputData {
    colors: Vec<u8>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            colors: s
                .chars()
                .map(|c| match c {
                    'r' => Ok(0),
                    'o' => Ok(1),
                    'y' => Ok(2),
                    'g' => Ok(3),
                    'b' => Ok(4),
                    'v' => Ok(5),
                    _ => Err(AocError::Invalid(format!("invalid char: {c}"))),
                })
                .collect::<Result<_, _>>()?,
        })
    }
}

fn move_to_color(from: u8, to: u8) -> u8 {
    let a = (NBR_COLORS + to - from) % NBR_COLORS;
    if a == 0 { NBR_COLORS } else { a }
}

impl InputData {
    fn solve_part1(&self) -> usize {
        let mut current = 0;
        let mut steps = 0;
        for to_color in &self.colors {
            steps += move_to_color(current, *to_color) as usize;
            current = *to_color;
        }
        steps
    }

    fn solve_part2(&self) -> usize {
        let mut rearranged = self.colors.clone();
        let mut current = 0;
        let mut steps = 0;
        let mut candidate_dist = 0;
        let mut candidate_idx = 0;
        let len = rearranged.len();
        for i in 0..len {
            for (j, next_color) in rearranged.iter().enumerate().skip(i) {
                let next_step = move_to_color(current, *next_color);
                if next_step > candidate_dist {
                    candidate_dist = next_step;
                    candidate_idx = j;
                    if candidate_dist == NBR_COLORS {
                        break;
                    }
                }
            }
            steps += candidate_dist as usize;
            candidate_dist = 0;
            if candidate_idx > i {
                rearranged.swap(i, candidate_idx);
            }
            current = rearranged[i];
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move() {
        assert_eq!(move_to_color(0, 1), 1);
        assert_eq!(move_to_color(1, 4), 3);
        assert_eq!(move_to_color(4, 4), 6);
        assert_eq!(move_to_color(4, 5), 1);
        assert_eq!(move_to_color(5, 4), 5);
    }

    #[test]
    fn part1_official_1() {
        assert_eq!("obbvb".parse::<InputData>().unwrap().solve_part1(), 16);
        assert_eq!("roygbv".parse::<InputData>().unwrap().solve_part1(), 11);
        assert_eq!("vbgyor".parse::<InputData>().unwrap().solve_part1(), 30);
        assert_eq!("vvvvvv".parse::<InputData>().unwrap().solve_part1(), 35);
    }

    #[test]
    fn part2_official_1() {
        assert_eq!("rybryb".parse::<InputData>().unwrap().solve_part2(), 32);
        assert_eq!("vrvbvg".parse::<InputData>().unwrap().solve_part2(), 33);
        assert_eq!("groovyyoyo".parse::<InputData>().unwrap().solve_part2(), 55);
        assert_eq!(
            "roygbvroygbvroygbv"
                .parse::<InputData>()
                .unwrap()
                .solve_part2(),
            103
        );
    }
}
