//! # 2026 day 11 - Day 11: Sprawling Warehouse
//!
//! For part 1, we can simply run the emulation through the input instructions from start to end,
//! and trivially get the answer. For part 2 however, although it might seem logical to just run
//! the instructions backwards and expand the possible ID:s, it very quickly erupts into many
//! million numbers.
//!
//! So instead of tracking individual candidate numbers, an evolving list of
//! ranges is developed while going backwards through the instructions. That list is pruned after
//! every instruction to join any overlapping or adjacent ranges, since it will otherwise also
//! explode in size rather quickly. Once all instructions have been processed, the answer can be
//! determined from the final list of ranges.
use crate::aoc_util::error::AocError;
use std::{ops::Range, str::FromStr};

const ITEM_NUMBER: i64 = 2026;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2()?.to_string(),
    ))
}

struct AccInstruction {
    value: i64,
    sign: i64,
    range: Range<i64>,
}

impl FromStr for AccInstruction {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["acc", "=", "acc", "+", v] => Ok(Self {
                value: v.parse()?,
                sign: 1,
                range: i64::MIN..i64::MAX,
            }),
            ["acc", "=", "acc", "+", v1, "if", "acc", ">", v2] => Ok(Self {
                value: v1.parse()?,
                sign: 1,
                range: v2.parse::<i64>()? + 1..i64::MAX,
            }),
            ["acc", "=", "acc", "+", v1, "if", "acc", "<", v2] => Ok(Self {
                value: v1.parse()?,
                sign: 1,
                range: i64::MIN..v2.parse()?,
            }),
            ["acc", "=", v, "-", "acc"] => Ok(Self {
                value: v.parse()?,
                sign: -1,
                range: i64::MIN..i64::MAX,
            }),
            ["acc", "=", v1, "-", "acc", "if", "acc", ">", v2] => Ok(Self {
                value: v1.parse()?,
                sign: -1,
                range: v2.parse::<i64>()? + 1..i64::MAX,
            }),
            ["acc", "=", v1, "-", "acc", "if", "acc", "<", v2] => Ok(Self {
                value: v1.parse()?,
                sign: -1,
                range: i64::MIN..v2.parse()?,
            }),
            _ => Err(AocError::Invalid(format!("invalid instruction: {s}"))),
        }
    }
}

impl AccInstruction {
    #[inline]
    fn process(&self, acc: i64) -> i64 {
        if self.range.contains(&acc) {
            self.value + self.sign * acc
        } else {
            acc
        }
    }

    /// Map a post-instruction bound back to its pre-image. `acc = X - acc` is a decreasing,
    /// +1-shifted mapping (half-open bounds); `acc = acc + X` is a plain increasing shift.
    #[inline]
    fn pre_image(&self, r: &Range<i64>) -> Result<impl Iterator<Item = Range<i64>>, AocError> {
        let map = |y: i64| -> Result<i64, AocError> {
            let mapped = if self.sign == -1 {
                self.value.checked_sub(y).and_then(|x| x.checked_add(1))
            } else {
                y.checked_sub(self.value)
            };
            mapped.ok_or_else(|| AocError::Overflow("pre_image".to_string()))
        };

        let r1 = r.start..r.end.min(self.range.start);
        let r2 = r.start.max(self.range.end)..r.end;
        let (lower, upper) = if self.sign == -1 {
            (map(r.end)?, map(r.start)?) // decreasing: bounds swap
        } else {
            (map(r.start)?, map(r.end)?)
        };
        let r3 = lower.max(self.range.start)..upper.min(self.range.end);
        Ok([r1, r2, r3].into_iter())
    }
}

struct InputData {
    instructions: Vec<AccInstruction>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            instructions: s
                .lines()
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> i64 {
        self.instructions
            .iter()
            .fold(ITEM_NUMBER, |acc, i| i.process(acc))
    }

    fn solve_part2(&self) -> Result<i64, AocError> {
        let item_nbr_range = ITEM_NUMBER..ITEM_NUMBER + 1;
        let mut id_ranges = vec![item_nbr_range];
        let mut next_id_ranges = Vec::new();

        for instr in self.instructions.iter().rev() {
            for id_range in id_ranges.drain(..) {
                for r in instr.pre_image(&id_range)? {
                    if !r.is_empty() {
                        next_id_ranges.push(r);
                    }
                }
            }

            // Merge overlapping ranges
            next_id_ranges.sort_unstable_by_key(|r| r.start);
            next_id_ranges.dedup_by(|r1, r2| {
                if r1.start <= r2.end {
                    r2.end = r2.end.max(r1.end);
                    true
                } else {
                    false
                }
            });

            (id_ranges, next_id_ranges) = (next_id_ranges, id_ranges);
        }

        id_ranges.iter().try_fold(0i64, |acc, range| {
            acc.checked_add(range.end - range.start)
                .ok_or_else(|| AocError::Overflow("final count".to_string()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 3545);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 40);
    }
}
