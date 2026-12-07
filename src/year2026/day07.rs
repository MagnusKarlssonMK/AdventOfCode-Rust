//! # 2026 day 7 - Lava Flows
//!
//! Part 2 idea not working; causes feedback loop when trying to look-up a node from an inverted node
//! Probably need to have them in separate maps and prioitize the normal one.
use crate::aoc_util::{error::AocError, point::Point};
use std::{collections::HashMap, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((solution_data.solve_part1()?, solution_data.solve_part2()?))
}

impl Point {
    #[inline]
    fn halfway(&self, other: &Point) -> Point {
        let x = self.x + (other.x - self.x) / 2;
        let y = self.y + (other.y - self.y) / 2;
        Point { x, y }
    }
}

#[derive(Clone)]
enum Location {
    At(Point),
    From(Point, String),
    Between(String, String),
    /// 'Inverted' Between: a is between b and c -> c = Surrounding(a, b) and b = Surrounding(a, c)
    Surrounding(String, String),
}

impl FromStr for Location {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["is", "at", p] => Ok(Self::At(p.parse()?)),
            ["is", p, "from", loc] => Ok(Self::From(p.parse()?, loc.to_string())),
            ["is", "between", loc1, "and", loc2] => {
                Ok(Self::Between(loc1.to_string(), loc2.to_string()))
            }
            _ => Err(AocError::Invalid(format!("invalid location: {s}"))),
        }
    }
}

impl Location {
    fn inverted(&self, from_loc: &str) -> Vec<(String, Location)> {
        let mut result = Vec::new();
        match self {
            Location::At(_) => (),
            Location::From(p, loc) => result.push((
                loc.to_string(),
                Location::From(Point { x: -p.x, y: -p.y }, from_loc.to_string()),
            )),
            Location::Between(loc1, loc2) => {
                result.push((
                    loc1.to_string(),
                    Location::Surrounding(from_loc.to_string(), loc2.to_string()),
                ));
                result.push((
                    loc2.to_string(),
                    Location::Surrounding(from_loc.to_string(), loc1.to_string()),
                ));
            }
            Location::Surrounding(_, _) => (),
        }
        result
    }
}

struct InputData {
    locations: HashMap<String, Location>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_location(s: &str) -> Result<(String, Location), AocError> {
            let (a, b) = s
                .split_once(' ')
                .ok_or_else(|| AocError::Invalid(format!("invalid location: {s}")))?;
            Ok((a.to_string(), b.parse()?))
        }
        let base_locations: HashMap<_, _> =
            s.lines().map(parse_location).collect::<Result<_, _>>()?;
        let mut locations = HashMap::new();
        for (k, v) in &base_locations {
            locations.insert(k.to_string(), v.clone());
            for (_a, _b) in v.inverted(k) {
                //locations.insert(a, b);
            }
        }
        Ok(Self { locations })
    }
}

impl InputData {
    fn find_coordinates(
        &self,
        needle: &str,
        seen: &mut HashMap<String, Point>,
    ) -> Result<Point, AocError> {
        if let Some(p) = seen.get(needle) {
            return Ok(*p);
        }
        match self.locations.get(needle) {
            Some(Location::At(p)) => {
                seen.insert(needle.to_string(), *p);
                Ok(*p)
            }
            Some(Location::From(p, loc)) => {
                let a = self.find_coordinates(loc, seen)?;
                let result = *p + a;
                seen.insert(needle.to_string(), result);
                Ok(result)
            }
            Some(Location::Between(loc1, loc2)) => {
                let a = self.find_coordinates(loc1, seen)?;
                let b = self.find_coordinates(loc2, seen)?;
                let result = a.halfway(&b);
                seen.insert(needle.to_string(), result);
                Ok(result)
            }
            Some(Location::Surrounding(loc1, loc2)) => {
                let a = self.find_coordinates(loc1, seen)?;
                let b = self.find_coordinates(loc2, seen)?;
                // 'a' is the midpoint between b and the wanted position
                let result = Point {
                    x: 2 * a.x - b.x,
                    y: 2 * a.y - b.y,
                };
                seen.insert(needle.to_string(), result);
                Ok(result)
            }
            None => Err(AocError::NoSolution),
        }
    }

    fn solve_part1(&self) -> Result<String, AocError> {
        let p = self.find_coordinates("SHOVEL", &mut HashMap::new())?;
        //let p = Point::new(-1, -1);
        Ok(p.to_string())
    }

    fn solve_part2(&self) -> Result<String, AocError> {
        //let p = self.find_coordinates("X", &mut HashMap::new())?;
        let p = Point::new(-1, -1);
        Ok(p.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), "10185,13797");
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), "2");
    }
}
