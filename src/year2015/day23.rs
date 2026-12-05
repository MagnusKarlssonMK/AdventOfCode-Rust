//! # 2015 day 23 - Opening the Turing Lock
//!
//! Straightforward emulation, the input program is fast so there is no need for any optimizations.
//! Registers `a` and `b` are represented as integer values `0` and `1` and used as integers in an
//! array.
use crate::aoc_util::error::AocError;
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

enum Instruction {
    Half(usize),
    Triple(usize),
    Increment(usize),
    Jump(i8),
    JumpIfEven(usize, i8),
    JumpIfOne(usize, i8),
}

impl FromStr for Instruction {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn map_reg(s: &str) -> Result<usize, AocError> {
            match s {
                "a" | "a," => Ok(0),
                "b" | "b," => Ok(1),
                _ => Err(AocError::Invalid(format!("invalid register: {s}"))),
            }
        }
        match s.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["hlf", r] => Ok(Self::Half(map_reg(r)?)),
            ["tpl", r] => Ok(Self::Triple(map_reg(r)?)),
            ["inc", r] => Ok(Self::Increment(map_reg(r)?)),
            ["jmp", o] => Ok(Self::Jump(o.parse()?)),
            ["jie", r, o] => Ok(Self::JumpIfEven(map_reg(r)?, o.parse()?)),
            ["jio", r, o] => Ok(Self::JumpIfOne(map_reg(r)?, o.parse()?)),
            _ => Err(AocError::Invalid(format!("invalid instruction: {s}"))),
        }
    }
}

struct InputData {
    program: Vec<Instruction>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            program: s
                .lines()
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn run_program(&self, init_a: u32) -> u32 {
        let mut regs = [init_a, 0];
        let mut sp = 0i8;
        // Note: sp < 0 will underflow the mapping to usize to a huge number, which will be out of
        // indexing range and ends the loop.
        while let Some(instr) = self.program.get(sp as usize) {
            match instr {
                Instruction::Half(r) => regs[*r] /= 2,
                Instruction::Triple(r) => regs[*r] *= 3,
                Instruction::Increment(r) => regs[*r] += 1,
                Instruction::Jump(o) => {
                    sp += o;
                    continue;
                }
                Instruction::JumpIfEven(r, o) => {
                    if regs[*r].is_multiple_of(2) {
                        sp += o;
                        continue;
                    }
                }
                Instruction::JumpIfOne(r, o) => {
                    if regs[*r] == 1 {
                        sp += o;
                        continue;
                    }
                }
            }
            sp += 1;
        }
        regs[1]
    }

    fn solve_part1(&self) -> u32 {
        self.run_program(0)
    }

    fn solve_part2(&self) -> u32 {
        self.run_program(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CUSTOM_1: &str = "inc a
jio a, +2
inc a
tpl a
hlf a
inc b
jie b, +2
inc b
jmp +1";

    const TEST_CUSTOM_2: &str = "inc b
inc b
jie b, +3
inc a
inc a
inc b";

    // Note: there are no useful test programs in the puzzle description.

    #[test]
    fn part1_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 2);
    }

    #[test]
    fn part1_custom_2() {
        let solution_data: InputData = TEST_CUSTOM_2.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 3);
    }

    #[test]
    fn part2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 2);
    }

    #[test]
    fn part2_custom_2() {
        let solution_data: InputData = TEST_CUSTOM_2.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 3);
    }
}
