//! # 2026 day 4 - Perilous Pier
//!
//! We don't need to actually figure out the colors to fill the question marks with; it's enough to
//! simply try a chunk size, scan all the generated chunks and see whether all colors in every
//! position is compatible.
//!
//! Note: while it could be possible to pre-emptively disqualify multiples of current chunk size
//! when conflicts are found, this actually makes it slower due to the overhead in bookkeeping, and
//! only a handful such multiples are actually found for part 2.
use crate::aoc_util::error::AocError;
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

struct Barcode {
    colors: Vec<u8>,
}

impl FromStr for Barcode {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            colors: s
                .bytes()
                .filter(|b| *b != b'\n' && *b != b'\r')
                .map(|b| {
                    if b"roygbv?".contains(&b) {
                        Ok(b)
                    } else {
                        Err(AocError::Invalid(format!("invalid color: {b}")))
                    }
                })
                .collect::<Result<_, _>>()?,
        })
    }
}

impl Barcode {
    fn minimum_instructions(&self) -> usize {
        let len = self.colors.len();

        for n in 1..len {
            let mut seen = vec![0u8; n]; // 0 means "no known color yet"
            let mut valid = true;

            for chunk in self.colors.chunks(n) {
                for (i, &color) in chunk.iter().enumerate() {
                    if color == b'?' {
                        continue;
                    }

                    if seen[i] == 0 {
                        seen[i] = color;
                    } else if seen[i] != color {
                        valid = false;
                        break;
                    }
                }
                if !valid {
                    break;
                }
            }
            if valid {
                return n;
            }
        }

        len
    }
}

struct InputData {
    barcodes: Vec<Barcode>,
    mega_barcode: Barcode,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let barcodes = s
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()?;
        let mega_barcode: Barcode = s.parse()?;
        Ok(Self {
            barcodes,
            mega_barcode,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> usize {
        self.barcodes.iter().map(|b| b.minimum_instructions()).sum()
    }

    fn solve_part2(&self) -> usize {
        self.mega_barcode.minimum_instructions()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TEST_OFFICIAL_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 16);
    }

    #[test]
    fn part1_custom_1() {
        // Cost == the full length of the input
        let solution_data: InputData = "bvyor".parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 5);
    }

    #[test]
    fn part2_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 16);
    }
}
