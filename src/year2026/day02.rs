//! # 2026 day 2 - Fulminating Farmland
//!
//! ## Part 1
//!
//! Just step through the input colors and calculate the distance. The main tricky thing is to keep
//! in mind that the modulo will wrap around to 6 rather than 0; moving to the same color will not
//! make us stay on the same spot.
//!
//! ## Part 2
//!
//! There is actually no need to rearrange anything; the maximum distance will be achieved by
//! moving to waypoints with the same color as long as possible, then moving to the color furthest
//! away (which is in backwards order). So if we were to rearrange the input the result would be
//! grouped in the order `r,v,b,g,y,o`. So its essentially a sorting function. But we can get the
//! answer by simply counting the number of waypoints of the same color (n) instead, and then
//! calculate the maximum distance from 6 * (n - 1) for each color, and then adding the distance
//! from moving from one color to the next.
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
        let mut steps = 0;
        let mut counts = [0usize; NBR_COLORS as usize];
        counts[0] = 1; // We start at 'r'
        for color in &self.colors {
            counts[*color as usize] += 1;
        }

        // Add the steps between waypoints of same color
        for c in &counts {
            steps += NBR_COLORS as usize * (c.saturating_sub(1));
        }

        // Add the steps between transitions
        let mut current_color = 0; // Start at 'r'; the maximum distance will be to follow the reverse order
        for (color, count) in counts.iter().enumerate().skip(1).rev() {
            if *count > 0 {
                steps += move_to_color(current_color, color as u8) as usize;
                current_color = color as u8;
            }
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
