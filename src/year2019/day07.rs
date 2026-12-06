//! # 2019 day 7 - Amplification Circuit
//!
//! ## Part 1
//!
//! Runs the program in all five amps in series, feeding each one the phase value and then the
//! output from the previous one (starting with zero), trying all permutations of phase values.
//! The answer is the largest final output value generated.
//!
//! ## Part 2
//!
//! Instead of just running the five amps in series, the output of the fifth amp is connected
//! back to the first, creating a feedback loop. The amps are again loaded with different
//! permutations of phase values (now starting from 5), and they are then let running until one amp
//! halts. The largest current output value at that point for all permutaitons gives the answer.
use crate::{
    aoc_util::{error::AocError, iter::permutations},
    year2019::intcode::*,
};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1()?.to_string(),
        solution_data.solve_part2()?.to_string(),
    ))
}

const P1_PHASE_START: isize = 0;
const P2_PHASE_START: isize = 5;
const NBR_AMPS: isize = 5;

struct InputData {
    program: Vec<isize>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            program: s
                .split(',')
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> Result<usize, AocError> {
        let mut result = 0;
        let mut amp = Intcode::new(&self.program);
        let phase_settings = (P1_PHASE_START..P1_PHASE_START + NBR_AMPS).collect::<Vec<isize>>();
        for phase_combinations in permutations(&phase_settings) {
            let mut out = 0;
            for phase in &phase_combinations {
                amp.reboot();
                amp.input_value(*phase);
                amp.input_value(out);
                let State::Output(o) = amp.run()? else {
                    unreachable!()
                };
                out = o;
            }
            result = result.max(out);
        }
        Ok(result as usize)
    }

    fn solve_part2(&self) -> Result<usize, AocError> {
        let mut result = 0;
        let mut amps = vec![Intcode::new(&self.program); NBR_AMPS as usize];
        let phase_settings = (P2_PHASE_START..P2_PHASE_START + NBR_AMPS).collect::<Vec<isize>>();
        for phase_combinations in permutations(&phase_settings) {
            for (amp, phase) in amps.iter_mut().zip(phase_combinations) {
                amp.reboot();
                amp.input_value(phase);
            }
            let mut out = 0;
            'outer: loop {
                for amp in amps.iter_mut() {
                    amp.input_value(out);
                    let State::Output(o) = amp.run()? else {
                        break 'outer;
                    };
                    out = o;
                }
            }
            result = result.max(out);
        }
        Ok(result as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "3,15,3,16,1002,16,10,16,1,16,15,15,4,15,99,0,0";

    const TEST_OFFICIAL_2: &str =
        "3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0";

    const TEST_OFFICIAL_3: &str = "3,31,3,32,1002,32,10,32,1001,31,-2,31,1007,31,0,33,1002,33,7,33,1,33,31,31,1,32,31,31,4,31,99,0,0,0";

    const TEST_OFFICIAL_4: &str =
        "3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5";

    const TEST_OFFICIAL_5: &str = "3,52,1001,52,-5,52,3,53,1,52,56,54,1007,54,5,55,1005,55,26,1001,54,-5,54,1105,1,12,1,53,54,53,1008,54,0,55,1001,55,1,55,2,53,55,53,4,53,1001,56,-1,56,1005,56,6,99,0,0,0,0,10";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 43210);
    }

    #[test]
    fn part1_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 54321);
    }

    #[test]
    fn part1_official_3() {
        let solution_data: InputData = TEST_OFFICIAL_3.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 65210);
    }

    #[test]
    fn part2_official_4() {
        let solution_data: InputData = TEST_OFFICIAL_4.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 139629729);
    }

    #[test]
    fn part2_official_5() {
        let solution_data: InputData = TEST_OFFICIAL_5.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 18216);
    }
}
