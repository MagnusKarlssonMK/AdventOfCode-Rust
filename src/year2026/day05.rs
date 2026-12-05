//! # 2026 day 5 - Rhythmic Factory
//!
//! ## Part 1
//!
//! Generate all possible combinations of 3 buttons, and collect the result in a HashSet to keep
//! only the unique numbers, and then take the total sum.
//!
//! ## Part 2
//!
//! Use a simple BFS to keep pressing buttons as long as a number not yet seen is generated, store
//! those numbers in a HashSet, and when all possibilities have been found, get the answer from the
//! total sum.
//!
//! ## Assumptions
//!
//! - `Append` adds a digit at the right side (end of) current value. Puzzle description is not
//!   entirely clear on this, as it is only using 9's in the example. This behavior matches the
//!   result with the example input.
//! - All numbers in the button inputs are single digits. The multiply example in the puzzle
//!   description uses `11`, but it never seems to occur in real input. Current parser will reject
//!   any input with multiple digits.
use crate::aoc_util::error::AocError;
use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

#[derive(Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_digit(c: &char) -> Result<u32, AocError> {
            c.to_digit(10)
                .ok_or_else(|| AocError::Invalid(format!("invalid button: {c}")))
        }
        match s.chars().collect::<Vec<_>>().as_slice() {
            ['[', v, ']'] => Ok(Self::Append(parse_digit(v)?)),
            ['[', '*', v, ']'] => Ok(Self::Multiply(parse_digit(v)?)),
            ['[', '/', v, ']'] => {
                let n = parse_digit(v)?;
                if n == 0 {
                    Err(AocError::Invalid(format!("divide by zero: {s}")))
                } else {
                    Ok(Self::Divide(n))
                }
            }
            ['[', v1, '-', '>', v2, ']'] => Ok(Self::Replace(parse_digit(v1)?, parse_digit(v2)?)),
            ['[', 'o', 'c', 't', ']'] => Ok(Self::Octal),
            ['[', 'b', 'k', 's', 'p', ']'] => Ok(Self::Backspace),
            _ => Err(AocError::Invalid(format!("invalid button: {s}"))),
        }
    }
}

impl Button {
    fn press(&self, input: u32) -> u32 {
        match self {
            Self::Append(v) => {
                // Assume that description means 'append at back'
                let n = input * 10 + v;
                if n > 9999 { input } else { n }
            }
            Self::Multiply(v) => {
                let n = input * *v;
                if n > 9999 { input } else { n }
            }
            Self::Divide(v) => input / v,
            Self::Replace(v1, v2) => {
                let mut i = input;
                let mut n = 0;
                if i == 0 {
                    if *v1 == 0 {
                        n = *v2;
                    }
                } else {
                    let mut place = 1;
                    while i > 0 {
                        let digit = i % 10;
                        let digit = if digit == *v1 { *v2 } else { digit };
                        n += digit * place;
                        place *= 10;
                        i /= 10;
                    }
                }
                n
            }
            Self::Octal => {
                let mut i = input;
                let mut n = 0;
                let mut place = 1;
                while i > 0 {
                    n += (i % 8) * place;
                    i /= 8;
                    place *= 10;
                }
                if n > 9999 { input } else { n }
            }
            Self::Backspace => input / 10,
        }
    }
}

struct InputData {
    buttons: Vec<Button>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            buttons: s
                .split_whitespace()
                .map(|b| b.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> u32 {
        fn process_buttons(buttons: &[&Button]) -> u32 {
            let mut v = 0;
            for b in buttons {
                v = b.press(v);
            }
            v
        }
        let mut numbers = HashSet::new();
        for b1 in &self.buttons {
            numbers.insert(process_buttons(&[b1]));
            for b2 in &self.buttons {
                numbers.insert(process_buttons(&[b1, b2]));
                for b3 in &self.buttons {
                    numbers.insert(process_buttons(&[b1, b2, b3]));
                }
            }
        }
        numbers.iter().sum()
    }

    fn solve_part2(&self) -> u32 {
        let mut numbers = HashSet::from([0]);
        let mut queue = VecDeque::from([0]);
        while let Some(display) = queue.pop_front() {
            for b in &self.buttons {
                let v = b.press(display);
                if numbers.insert(v) {
                    queue.push_back(v);
                }
            }
        }
        numbers.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn buttons() {
        let b = Button::Append(3);
        assert_eq!(b.press(1), 13);
        assert_eq!(b.press(2456), 2456);
        let b = Button::Multiply(3);
        assert_eq!(b.press(4), 12);
        assert_eq!(b.press(9876), 9876);
        let b = Button::Divide(3);
        assert_eq!(b.press(23), 7);
        let b = Button::Replace(3, 7);
        assert_eq!(b.press(3732), 7772);
        let b = Button::Octal;
        assert_eq!(b.press(123), 173);
        assert_eq!(b.press(173), 255);
        assert_eq!(b.press(9999), 9999);
        let b = Button::Backspace;
        assert_eq!(b.press(26), 2);
    }

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 4268);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 35332647);
    }
}
