//! # 2019 day 8 - Space Image Format
use crate::aoc_util::{error::AocError, grid::Grid};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

#[cfg(not(test))]
const IMAGE_WIDTH: usize = 25;
#[cfg(not(test))]
const IMAGE_HEIGHT: usize = 6;
#[cfg(test)]
const IMAGE_WIDTH: usize = 2;
#[cfg(test)]
const IMAGE_HEIGHT: usize = 2;
const WHITE: u8 = 1;
const TRANSPARENT: u8 = 2;

#[derive(Debug)]
struct InputData {
    pixel_layers: Vec<Vec<u8>>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (chunks, remainder) = s.as_bytes().as_chunks::<{ IMAGE_WIDTH * IMAGE_HEIGHT }>();
        if !remainder.is_empty() {
            return Err(AocError::Invalid(format!(
                "image data length {} is not a multiple of {}x{}",
                s.len(),
                IMAGE_WIDTH,
                IMAGE_HEIGHT
            )));
        }
        Ok(Self {
            pixel_layers: chunks
                .iter()
                .map(|layer| {
                    layer
                        .iter()
                        .map(|b| match b {
                            b'0' => Ok(0),
                            b'1' => Ok(1),
                            b'2' => Ok(2),
                            _ => Err(AocError::Invalid(format!("invalid char: {b}"))),
                        })
                        .collect::<Result<_, _>>()
                })
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> u32 {
        // Least amount of zeroes == most amount of ones+twos
        let (ones, twos) = self
            .pixel_layers
            .iter()
            .map(|layer| {
                layer.iter().fold((0u32, 0u32), |(ones, twos), p| {
                    (ones + (*p & 1) as u32, twos + (*p >> 1) as u32)
                })
            })
            .max_by_key(|(ones, twos)| ones + twos)
            .expect("layers can't be empty");
        ones * twos
    }

    fn solve_part2(&self) -> String {
        let mut image = Grid::new(IMAGE_WIDTH, IMAGE_HEIGHT, &' ');
        for layer in &self.pixel_layers {
            for (iv, lv) in image
                .elements
                .iter_mut()
                .zip(layer)
                .filter(|(iv, lv)| **iv == ' ' && **lv != TRANSPARENT)
            {
                // Mark the white points with '#' to make it more readable
                *iv = if *lv == WHITE { '#' } else { '.' };
            }
        }
        image.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: This input has two layers without any zero digits, so it can't be used reliably for part 1
    const TEST_OFFICIAL_1: &str = "0222112222120000";

    const TEST_CUSTOM_1: &str = "0222122110200000";

    #[test]
    fn part1_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 4);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), "\n.#\n#.\n");
    }

    #[test]
    fn parser_invalid_input() {
        // Incomplete chunks
        let err = "0221011".parse::<InputData>().unwrap_err();
        assert!(matches!(err, AocError::Invalid(_)));
        // Invalid character
        let err = "02230110".parse::<InputData>().unwrap_err();
        assert!(matches!(err, AocError::Invalid(_)));
    }
}
