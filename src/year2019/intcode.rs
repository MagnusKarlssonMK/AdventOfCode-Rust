//! # Intcode
//!
//! Contains the implementation of the Intcode emulator.
use crate::aoc_util::error::AocError;
use std::collections::VecDeque;

const ADD_MEMORY_SIZE: usize = 5_000;

#[derive(Debug, PartialEq)]
pub enum State {
    Input,
    Output(isize),
    Halted,
}

#[derive(Clone)]
pub struct Intcode {
    /// Instruction pointer
    i_p: usize,
    /// Relative base
    base: isize,
    /// Program + memory
    program: Vec<isize>,
    /// Input mailbox
    input_buffer: VecDeque<isize>,
    /// Program backup for rebooting
    backup: Vec<isize>,
}

enum ParameterMode {
    Position,
    Immediate,
    RelativeBase,
}

impl ParameterMode {
    fn from_int(n: isize) -> Result<Self, AocError> {
        match n % 10 {
            0 => Ok(Self::Position),
            1 => Ok(Self::Immediate),
            2 => Ok(Self::RelativeBase),
            _ => Err(AocError::Invalid(format!(
                "Intcode unknown parameter mode value: {n}"
            ))),
        }
    }
}

impl Intcode {
    /// Creates a new Intcode computer loaded with the program given in `prog`.
    pub fn new(prog: &[isize]) -> Self {
        let mut program = Vec::with_capacity(prog.len() + ADD_MEMORY_SIZE);
        program.extend_from_slice(prog);
        program.resize(prog.len() + ADD_MEMORY_SIZE, 0);
        let backup = prog.to_vec();
        Self {
            i_p: 0,
            base: 0,
            program,
            input_buffer: VecDeque::new(),
            backup,
        }
    }

    /// Resets the program state to original
    pub fn reboot(&mut self) {
        self.program = Vec::with_capacity(self.backup.len() + ADD_MEMORY_SIZE);
        self.program.extend_from_slice(&self.backup);
        self.program.resize(self.backup.len() + ADD_MEMORY_SIZE, 0);
        self.i_p = 0;
        self.base = 0;
        self.input_buffer.clear();
    }

    /// Runs the Intcode computer until it changes state.
    pub fn run(&mut self) -> Result<State, AocError> {
        loop {
            let op_code = self.program[self.i_p];
            match op_code % 100 {
                1 => {
                    // Add
                    let a_vec: Vec<usize> = (1..=3)
                        .map(|i| self.arg_address(op_code, i))
                        .collect::<Result<_, _>>()?;
                    self.program[a_vec[2]] = self.program[a_vec[0]] + self.program[a_vec[1]];
                    self.i_p += 4;
                }
                2 => {
                    // Mul
                    let a_vec: Vec<usize> = (1..=3)
                        .map(|i| self.arg_address(op_code, i))
                        .collect::<Result<_, _>>()?;
                    self.program[a_vec[2]] = self.program[a_vec[0]] * self.program[a_vec[1]];
                    self.i_p += 4;
                }
                3 => {
                    // Input
                    if let Some(v) = self.input_buffer.pop_front() {
                        let mode = ParameterMode::from_int(op_code / 100)?;
                        let address = self.get_address(mode, 1);
                        self.program[address] = v;
                        self.i_p += 2;
                    } else {
                        break Ok(State::Input);
                    }
                }
                4 => {
                    // Output
                    let mode = ParameterMode::from_int(op_code / 100)?;
                    let address = self.get_address(mode, 1);
                    let out = self.program[address];
                    self.i_p += 2;
                    break Ok(State::Output(out));
                }
                5 => {
                    // Jump-if-true
                    let mode1 = ParameterMode::from_int(op_code / 100)?;
                    let first_address = self.get_address(mode1, 1);
                    if self.program[first_address] != 0 {
                        let mode2 = ParameterMode::from_int(op_code / 1000)?;
                        let second_address = self.get_address(mode2, 2);
                        let target = self.program[second_address];
                        self.i_p = usize::try_from(target).map_err(|_| {
                            AocError::Invalid(format!("Intcode: invalid jump target: {target}"))
                        })?;
                    } else {
                        self.i_p += 3;
                    }
                }
                6 => {
                    // Jump-if-false
                    let mode1 = ParameterMode::from_int(op_code / 100)?;
                    let first_address = self.get_address(mode1, 1);
                    if self.program[first_address] == 0 {
                        let mode2 = ParameterMode::from_int(op_code / 1000)?;
                        let second_address = self.get_address(mode2, 2);
                        let target = self.program[second_address];
                        self.i_p = usize::try_from(target).map_err(|_| {
                            AocError::Invalid(format!("Intcode: invalid jump target: {target}"))
                        })?;
                    } else {
                        self.i_p += 3;
                    }
                }
                7 => {
                    // Less-than
                    let a_vec: Vec<usize> = (1..=3)
                        .map(|i| self.arg_address(op_code, i))
                        .collect::<Result<_, _>>()?;
                    self.program[a_vec[2]] = if self.program[a_vec[0]] < self.program[a_vec[1]] {
                        1
                    } else {
                        0
                    };
                    self.i_p += 4;
                }
                8 => {
                    // Equals
                    let a_vec: Vec<usize> = (1..=3)
                        .map(|i| self.arg_address(op_code, i))
                        .collect::<Result<_, _>>()?;
                    self.program[a_vec[2]] = if self.program[a_vec[0]] == self.program[a_vec[1]] {
                        1
                    } else {
                        0
                    };
                    self.i_p += 4;
                }
                9 => {
                    // Adjust relative base
                    let mode = ParameterMode::from_int(op_code / 100)?;
                    let first_address = self.get_address(mode, 1);
                    self.base += self.program[first_address];
                    self.i_p += 2;
                }
                99 => {
                    // Halt
                    break Ok(State::Halted);
                }
                _ => {
                    // Unknown opcode
                    return Err(AocError::Invalid(format!(
                        "Intcode: unknown opcode: {op_code}"
                    )));
                }
            }
        }
    }

    /// Puts an input value in the inbox of the computer.
    pub fn input_value(&mut self, val: isize) {
        self.input_buffer.push_back(val);
    }

    /// Overwrites the specified position in memory with the given value.
    pub fn overwrite_pos(&mut self, pos: usize, val: isize) {
        self.program[pos] = val;
    }

    /// Returns the current value at a certain position in memory.
    pub fn read_pos(&self, pos: usize) -> isize {
        self.program[pos]
    }

    #[inline]
    fn arg_address(&self, op_code: isize, arg: usize) -> Result<usize, AocError> {
        let mode = ParameterMode::from_int(op_code / (10_isize.pow(arg as u32 + 1)))?;
        Ok(self.get_address(mode, arg))
    }

    #[inline]
    fn get_address(&self, mode: ParameterMode, offset: usize) -> usize {
        let idx = self.i_p + offset;
        match mode {
            ParameterMode::Position => self.program[idx] as usize,
            ParameterMode::Immediate => idx,
            ParameterMode::RelativeBase => (self.base + self.program[idx]) as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day2_part1_example_1() {
        let mut testcpu = Intcode::new(&[1, 0, 0, 0, 99]);
        testcpu.run().unwrap();
        for (i, v) in [2, 0, 0, 0, 99].iter().enumerate() {
            assert_eq!(*v, testcpu.program[i]);
        }
    }

    #[test]
    fn day2_part1_example_2() {
        let mut testcpu = Intcode::new(&[2, 3, 0, 3, 99]);
        testcpu.run().unwrap();
        for (i, v) in [2, 3, 0, 6, 99].iter().enumerate() {
            assert_eq!(*v, testcpu.program[i]);
        }
    }

    #[test]
    fn day2_part1_example_3() {
        let mut testcpu = Intcode::new(&[2, 4, 4, 5, 99, 0]);
        testcpu.run().unwrap();
        for (i, v) in [2, 4, 4, 5, 99, 9801].iter().enumerate() {
            assert_eq!(*v, testcpu.program[i]);
        }
    }

    #[test]
    fn day2_part1_example_4() {
        let mut testcpu = Intcode::new(&[1, 1, 1, 4, 99, 5, 6, 0, 99]);
        testcpu.run().unwrap();
        for (i, v) in [30, 1, 1, 4, 2, 5, 6, 0, 99].iter().enumerate() {
            assert_eq!(*v, testcpu.program[i]);
        }
    }

    #[test]
    fn day9_quine() {
        let quine: [isize; 16] = [
            109, 1, 204, -1, 1001, 100, 1, 100, 1008, 100, 16, 101, 1006, 101, 0, 99,
        ];
        let mut testcpu = Intcode::new(&quine);
        for v in quine.iter() {
            let out = testcpu.run().unwrap();
            assert_eq!(State::Output(*v), out);
        }
    }
}
