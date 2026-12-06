//! # 2019 day 9 - Sensor Boost
use crate::{
    aoc_util::error::AocError,
    year2019::intcode::{Intcode, State},
};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1()?.to_string(),
        solution_data.solve_part2()?.to_string(),
    ))
}

struct InputData {
    program: Vec<isize>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            program: s.split(',').map(|n| n.parse()).collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn get_keycode(&self, start_value: isize) -> Result<isize, AocError> {
        let mut computer = Intcode::new(&self.program);
        computer.input_value(start_value);
        let State::Output(out) = computer.run()? else {
            return Err(AocError::NoSolution);
        };
        Ok(out)
    }

    fn solve_part1(&self) -> Result<isize, AocError> {
        self.get_keycode(1)
    }

    fn solve_part2(&self) -> Result<isize, AocError> {
        self.get_keycode(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "104,1125899906842624,99";

    const TEST_OFFICIAL_2: &str = "1102,34915192,34915192,7,4,7,99,0";

    #[test]
    fn part1_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 1125899906842624);
    }

    #[test]
    fn part2_official_3() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 1219070632396864);
    }
}
