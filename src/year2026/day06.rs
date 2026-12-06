//! # 2026 day 6 - Obscured Airfield
//!
//! The first step is like building a jigsaw puzzle; backwards from how grid problems usually
//! start, we have now been given the graph and need to build the grid. We don't know anything
//! about orientation yet, so put any corner (one of the four nodes with just two neighbors) in
//! point (0,0) and build from there. Once the grid has been completed, the middle of the grid is
//! easy to find.
//!
//! For the second part, we need to figure out the orientation based on three given coordinates,
//! which is quite similar to aligning the orientation of a QR code. Generate all transformations
//! of the given points and try until it matches the given reference values.
use crate::aoc_util::{error::AocError, grid::Grid, point::*};
use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2(ID_ONE, ID_TWO, ID_THREE, P2_TARGET)?,
    ))
}

const ID_ONE: Point = Point::new(47, 30);
const ID_TWO: Point = Point::new(29, 59);
const ID_THREE: Point = Point::new(56, 35);
const P2_TARGET: u32 = 2026;

#[derive(Debug)]
struct InputData {
    light_grid: Grid<u32>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut light_connections = HashMap::new();
        for line in s.lines() {
            let (left, right) = line
                .split_once('-')
                .ok_or_else(|| AocError::Invalid(format!("missing dash: {line}")))?;
            let light1 = left.parse()?;
            for r in right.split(',') {
                let light2 = r.parse()?;
                light_connections
                    .entry(light1)
                    .or_insert(HashSet::new())
                    .insert(light2);
                light_connections
                    .entry(light2)
                    .or_insert(HashSet::new())
                    .insert(light1);
            }
        }
        let nbr_lights = light_connections.len();
        // Start building the grid.
        let side_len = nbr_lights.isqrt();
        if side_len * side_len != nbr_lights {
            return Err(AocError::Invalid(format!(
                "non-square grid, got {nbr_lights} lights"
            )));
        }
        let mut light_grid = Grid::new(side_len, side_len, &0);
        // Find any corner to start with
        let (start_value, mut neighbors) = light_connections
            .iter()
            .find(|(_, v)| v.len() == 2)
            .ok_or_else(|| AocError::Invalid("found no corner".to_string()))?;
        light_grid.set_point(&ORIGIN, *start_value);
        let mut seen = HashSet::from([*start_value]);
        // Fill the first row
        'outer: for p in (1..side_len).map(|x| Point::new(x as i32, 0)) {
            for next_val in neighbors {
                if let Some(v) = light_connections.get(next_val)
                    && v.len() < 4
                    && !seen.contains(next_val)
                {
                    light_grid.set_point(&p, *next_val);
                    seen.insert(*next_val);
                    neighbors = v;
                    continue 'outer;
                }
            }
            return Err(AocError::Invalid("broken outline path".to_string()));
        }

        // Fill the rest of the elements
        for y in 1..side_len {
            for p in (0..side_len).map(|x| Point::new(x as i32, y as i32)) {
                let up_neighbor = p + UP;
                let up_val = light_grid
                    .get_ref(&up_neighbor)
                    .expect("up neighbor must exist");
                let new_val = light_connections[up_val]
                    .iter()
                    .find(|&v| !seen.contains(v))
                    .ok_or_else(|| {
                        AocError::Invalid(format!("missing open neighbor for value: {up_val}"))
                    })?;
                light_grid.set_point(&p, *new_val);
                seen.insert(*new_val);
            }
        }
        if seen.len() != nbr_lights {
            return Err(AocError::Invalid(
                "not all lights placed on grid".to_string(),
            ));
        }
        Ok(Self { light_grid })
    }
}

impl InputData {
    fn solve_part1(&self) -> u32 {
        let middle = self.light_grid.elements.len() / 2;
        self.light_grid.elements[middle]
    }

    fn solve_part2(
        &self,
        ref_one: Point,
        ref_two: Point,
        ref_three: Point,
        target_id: u32,
    ) -> Result<String, AocError> {
        fn transforms(p: Point) -> [Point; 8] {
            [
                p,                      // Original
                Point::new(-p.x, p.y),  // Vertical flip
                Point::new(p.x, -p.y),  // Horizontal flip
                Point::new(-p.x, -p.y), // Rotate 180
                p.rotate_right(),       // Rotate right
                Point::new(p.y, p.x),   // Rotate right and horizontal flip
                Point::new(-p.y, -p.x), // Rotate right and vertical flip
                p.rotate_left(),        // Rotate left
            ]
        }
        let ref_v12 = ref_two - ref_one;
        let ref_v13 = ref_three - ref_one;

        let pos1 = self.light_grid.find(&1).ok_or(AocError::NoSolution)?;
        let pos2 = self.light_grid.find(&2).ok_or(AocError::NoSolution)?;
        let pos3 = self.light_grid.find(&3).ok_or(AocError::NoSolution)?;
        let pos_target = self
            .light_grid
            .find(&target_id)
            .ok_or(AocError::NoSolution)?;

        let v12_candidates = transforms(pos2 - pos1);
        let v13_candidates = transforms(pos3 - pos1);
        let target_candidates = transforms(pos_target - pos1);

        for ((&v12, v13), v_target) in v12_candidates
            .iter()
            .zip(v13_candidates)
            .zip(target_candidates)
        {
            if v12 == ref_v12 && v13 == ref_v13 {
                let target = ref_one + v_target;
                return Ok(format!("{},{}", target.x, target.y));
            }
        }
        Err(AocError::NoSolution)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 6);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(
            solution_data
                .solve_part2(
                    Point::new(11, 20),
                    Point::new(10, 22),
                    Point::new(12, 20),
                    7
                )
                .unwrap(),
            "12,22"
        );
    }

    #[test]
    fn parser_invalid_input() {
        // Missing path
        let err = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1"
            .parse::<InputData>()
            .unwrap_err();
        assert!(matches!(err, AocError::Invalid(_)));
        // Non-square
        let err = "6-9,1,5\n1-4,6\n5-6,2\n9-2,4"
            .parse::<InputData>()
            .unwrap_err();
        assert!(matches!(err, AocError::Invalid(_)));
        // Non-square and missing element
        let err = "6-9,1\n1-4,6\n9-2,4".parse::<InputData>().unwrap_err();
        assert!(matches!(err, AocError::Invalid(_)));
    }
}
