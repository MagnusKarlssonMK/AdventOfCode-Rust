//! # 2021 day 13 - Transparent Origami
//!
//! Fold the dots in the order the instructions give them. Folding is not commutative, because the
//! sheet shrinks as it goes, so each fold line is only reached by the paper as it stands at that
//! point; reversing the list gives a different answer. Dots that land on the same cell collapse
//! into one, so the count can fall at any fold. Part 1 reports that count after the first fold,
//! and Part 2 renders the sheet once every fold has been applied.
use crate::aoc_util::{
    error::{AocError, OptionExt},
    grid::Grid,
    point::Point,
};
use std::{collections::HashSet, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve();
    Ok((p1.to_string(), p2))
}

#[derive(Debug)]
enum Folding {
    AlongX(i32),
    AlongY(i32),
}

impl FromStr for Folding {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (left, right) = s
            .split_once('=')
            .ok_or_else(|| AocError::Invalid(format!("invalid folding: {s}")))?;
        let v: i32 = right.parse()?;
        if v < 0 {
            return Err(AocError::Invalid(format!(
                "negative folding coordinate: {s}"
            )));
        }
        match left {
            "fold along x" => Ok(Self::AlongX(v)),
            "fold along y" => Ok(Self::AlongY(v)),
            _ => Err(AocError::Invalid(format!("invalid folding: {s}"))),
        }
    }
}

struct InputData {
    initial_points: Vec<Point>,
    foldings: Vec<Folding>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (points, foldings) = s.split_once("\n\n").ctx("block separator missing")?;
        let initial_points: Vec<_> = points
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()?;
        if initial_points.is_empty() {
            return Err(AocError::Invalid("initial points empty".to_string()));
        }
        let foldings: Vec<_> = foldings
            .lines()
            .map(|line| line.parse())
            .collect::<Result<_, _>>()?;
        if foldings.is_empty() {
            return Err(AocError::Invalid("foldings empty".to_string()));
        }
        Ok(Self {
            initial_points,
            foldings,
        })
    }
}

impl InputData {
    fn solve(&self) -> (usize, String) {
        let mut dots: HashSet<_> = self.initial_points.iter().copied().collect();
        let mut width = dots
            .iter()
            .max_by_key(|d| d.x)
            .expect("points can not be empty")
            .x;
        let mut height = dots
            .iter()
            .max_by_key(|d| d.y)
            .expect("points can not be empty")
            .y;
        let mut p1 = 0;
        for (idx, fold) in self.foldings.iter().enumerate() {
            let mut new_dots = HashSet::new();
            match fold {
                Folding::AlongX(v) => {
                    for dot in &dots {
                        if dot.x > *v {
                            new_dots.insert(Point::new(2 * v - dot.x, dot.y));
                        } else {
                            new_dots.insert(*dot);
                        }
                    }
                    width = *v;
                }
                Folding::AlongY(v) => {
                    for dot in &dots {
                        if dot.y > *v {
                            new_dots.insert(Point::new(dot.x, 2 * v - dot.y));
                        } else {
                            new_dots.insert(*dot);
                        }
                    }
                    height = *v;
                }
            }
            dots = new_dots;
            if idx == 0 {
                p1 = dots.len();
            }
        }
        let mut grid = Grid::new(width as usize, height as usize, &'.');
        for dot in &dots {
            grid.set_point(dot, '#');
        }
        (p1, "\n".to_string() + &grid.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "6,10
0,14
9,10
0,3
10,4
4,11
6,0
6,12
4,1
0,13
10,12
3,4
3,0
8,4
1,10
2,14
8,10
9,0

fold along y=7
fold along x=5";

    const TEST_CUSTOM_1: &str = "0,0
0,1
0,5
4,0

fold along x=3
fold along y=3";

    #[test]
    fn parts1_2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let (p1, p2) = solution_data.solve();
        assert_eq!(p1, 17);
        assert_eq!(p2, "\n#####\n#...#\n#...#\n#...#\n#####\n.....\n.....\n");
    }

    #[test]
    fn parts1_2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        let (p1, p2) = solution_data.solve();
        assert_eq!(p1, 4);
        assert_eq!(p2, "\n#.#\n#..\n...\n");
    }

    #[test]
    fn parser_invalid_input() {
        for input in [
            "6,10\nfold along y=7",  // missing block separator
            "0,0\n\nfold along z=7", // bad axis
            "0,0\n\nfold along y=x", // non-numeric coordinate
            "0,0\n\nfold along y=-1", // negative coordinate
            "\n\nfold along y=1",    // empty point block
            "0,0\n\n",               // empty fold block
        ] {
            assert!(
                input.parse::<InputData>().is_err(),
                "expected error for {input:?}"
            );
        }
    }
}
