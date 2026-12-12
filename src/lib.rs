use aoc_util::error::AocError;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

pub mod aoc_util {
    pub mod error;
    pub mod frac;
    pub mod grid;
    pub mod hash;
    pub mod iter;
    pub mod math;
    pub mod md5;
    pub mod point;
    pub mod thread;
}
pub mod year2015;
pub mod year2016;
pub mod year2017;
pub mod year2018;
pub mod year2019;
pub mod year2020;
pub mod year2021;
pub mod year2022;
pub mod year2023;
pub mod year2024;
pub mod year2025;
pub mod year2026;

macro_rules! solvers {
    ( $( $ymod:ident => [ $( $dmod:ident ),* $(,)? ] ),* $(,)? ) => {
        /// Dispatches to the solver for the given `year_key` (`"yearYYYY"`)
        /// and `day_key` (`"dayDD"`, zero-padded).
        pub fn dispatch(
            year_key: &str,
            day_key: &str,
            input: &str,
        ) -> Result<(String, String), AocError> {
            let input = input.trim_end();
            if input.is_empty() {
                return Err(AocError::Invalid("empty input".to_string()));
            }
            match year_key {
                $(
                    stringify!($ymod) => match day_key {
                        $( stringify!($dmod) => $ymod::$dmod::solve(input), )*
                        _ => Err(AocError::NotImplemented("day")),
                    },
                )*
                _ => Err(AocError::NotImplemented("year")),
            }
        }

        /// Returns `Ok(())` if a solver exists for the given keys, or a
        /// descriptive error otherwise.
        fn is_implemented(year_key: &str, day_key: &str) -> Result<(), AocError> {
            match year_key {
                $(
                    stringify!($ymod) => match day_key {
                        $( stringify!($dmod) => Ok(()), )*
                        _ => Err(AocError::NotImplemented("day")),
                    },
                )*
                _ => Err(AocError::NotImplemented("year")),
            }
        }
    };
}

solvers! {
    year2015 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day14, day15, day16, day17, day18, day19, day21, day23, day24, day25],
    year2016 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25],
    year2017 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25],
    year2018 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12],
    year2019 => [day01, day02, day03, day04, day05, day06, day07, day08, day09],
    year2020 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18],
    year2021 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16],
    year2022 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15],
    year2023 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21],
    year2024 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25],
    year2025 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12],
    year2026 => [day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12],
}

pub struct Config {
    pub year: u16,
    pub day: u8,
}

impl Config {
    pub fn build(mut args: impl Iterator<Item = String>) -> Result<Config, String> {
        args.next(); // program name

        let year = args
            .next()
            .ok_or("missing year")?
            .parse()
            .map_err(|_| "year must be a number".to_string())?;

        let day = args
            .next()
            .ok_or("missing day")?
            .parse()
            .map_err(|_| "day must be a number".to_string())?;

        Ok(Config { year, day })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let year_key = format!("year{}", config.year);
    let day_key = format!("day{:02}", config.day);

    is_implemented(&year_key, &day_key)?;

    let filename = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("AdventOfCode-Input")
        .join(config.year.to_string())
        .join(format!("{day_key}.txt"));
    let aoc_input = fs::read_to_string(filename)?;

    // Run solver
    let timer = Instant::now();
    let (p1, p2) = dispatch(&year_key, &day_key, &aoc_input)?;
    let t = timer.elapsed().as_micros();
    println!("Part 1: {p1}\nPart 2: {p2}\nCompleted in: {t} μs");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_rejects_empty_input() {
        for input in ["", "  \n"] {
            let err = dispatch("year2021", "day01", input).unwrap_err();
            assert_eq!(err, AocError::Invalid("empty input".to_string()));
        }
    }
}
