//! # 2026 day 10 - Icy Expanse
//!
//! All robots are walled off from each other with exactly one shelter reachable for every robot.
//! So the robots can never collide / overlap, and there is never any question of which shelter
//! each robot should end up in. So as a first step, the grids for each area are flood-filled from
//! every robots starting position, generating an individual map of closest distance to target for
//! each robot.
//!
//! This is then used to trivially get the answer for part 1. For part 2, it can be used for an A*
//! search with the current position of each robot as state, and the heuristic is the largest of
//! the minimum distances to target for all robots.
use crate::aoc_util::{error::AocError, grid::Grid, hash::*, point::*};
use std::{collections::VecDeque, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1()?.to_string(),
        solution_data.solve_part2()?.to_string(),
    ))
}

const MAX_ROBOTS: usize = 16;
const DIRS: [Point; 4] = [RIGHT, DOWN, LEFT, UP];

#[derive(Clone)]
struct Robot {
    next: Vec<[u16; 4]>,
    start: u16,
    goal: u16,
    dist_to_goal: Vec<u16>,
}

impl Robot {
    fn from_grid(grid: &Grid<bool>, start: Point, shelters: &[Point]) -> Result<Self, AocError> {
        let mut cells = Vec::new();
        let mut index: std::collections::HashMap<Point, u16> = std::collections::HashMap::new();
        let mut queue = VecDeque::new();

        index.insert(start, 0u16);
        cells.push(start);
        queue.push_back(start);
        while let Some(p) = queue.pop_front() {
            for n in DIRS.map(|d| p + d) {
                if grid.get_ref(&n) == Some(&true) && !index.contains_key(&n) {
                    let id = cells.len() as u16;
                    index.insert(n, id);
                    cells.push(n);
                    queue.push_back(n);
                }
            }
        }

        let goal = cells
            .iter()
            .position(|p| shelters.contains(p))
            .ok_or(AocError::NoSolution)? as u16;

        let mut next = vec![[0u16; 4]; cells.len()];
        for (i, &p) in cells.iter().enumerate() {
            for (dir_idx, &d) in DIRS.iter().enumerate() {
                let n = p + d;
                next[i][dir_idx] = index.get(&n).copied().unwrap_or(i as u16);
            }
        }

        // Shortest path distance from every cell to goal (individual movement).
        let mut dist_to_goal = vec![u16::MAX; cells.len()];
        let mut q = VecDeque::new();
        dist_to_goal[goal as usize] = 0;
        q.push_back(goal);
        while let Some(cur) = q.pop_front() {
            let nd = dist_to_goal[cur as usize] + 1;
            let p = cells[cur as usize];
            for &d in &DIRS {
                let n = p + d;
                if let Some(&ni) = index.get(&n)
                    && dist_to_goal[ni as usize] == u16::MAX
                {
                    dist_to_goal[ni as usize] = nd;
                    q.push_back(ni);
                }
            }
        }

        Ok(Self {
            next,
            start: 0,
            goal,
            dist_to_goal,
        })
    }
}

struct Region {
    robots: Vec<Robot>,
}

impl FromStr for Region {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let y_max = s.lines().count();
        let x_max = s.chars().filter(|&c| c != '\n').count() / y_max;
        let mut grid = Grid::new(x_max, y_max, &false);
        let mut robot_points = Vec::new();
        let mut shelter_points = Vec::new();

        for (i, c) in s.chars().filter(|&c| c != '\n').enumerate() {
            match c {
                '#' => (),
                '.' => grid.elements[i] = true,
                '@' => {
                    grid.elements[i] = true;
                    robot_points.push(grid.get_point(i));
                }
                'S' => {
                    grid.elements[i] = true;
                    shelter_points.push(grid.get_point(i));
                }
                _ => {
                    return Err(AocError::Invalid(format!("invalid region tile: {c}")));
                }
            }
        }

        let n = robot_points.len();
        if (n) > MAX_ROBOTS {
            Err(AocError::Invalid(format!(
                "too many robots: {n} (max {MAX_ROBOTS})"
            )))
        } else {
            Ok(Self {
                robots: robot_points
                    .iter()
                    .map(|r| Robot::from_grid(&grid, *r, &shelter_points))
                    .collect::<Result<_, _>>()?,
            })
        }
    }
}

impl Region {
    /// Determines the fewest total number of instructions required to get all robots to a shelter
    /// when robots are given instructions individually (part 1).
    fn fewest_instructions_individual(&self) -> Result<u64, AocError> {
        self.robots.iter().try_fold(0, |acc, r| {
            let d = r.dist_to_goal[r.start as usize];
            if d == u16::MAX {
                Err(AocError::NoSolution)
            } else {
                Ok(acc + d as u64)
            }
        })
    }

    /// Determines the fewest number of instructions in broadcast mode (part 2) to get all robots
    /// to a shelter simultaneously.
    fn fewest_instructions_broadcast(&self) -> Result<u64, AocError> {
        let n = self.robots.len();
        let mut start = [0u16; MAX_ROBOTS];
        let mut goal = [0u16; MAX_ROBOTS];
        for (i, r) in self.robots.iter().enumerate() {
            start[i] = r.start;
            goal[i] = r.goal;
        }

        if start[..n] == goal[..n] {
            return Ok(0);
        }

        let heuristic = |state: &[u16; MAX_ROBOTS]| -> u16 {
            self.robots.iter().enumerate().fold(0, |acc, (i, r)| {
                let d = r.dist_to_goal[state[i] as usize];
                if d > acc { d } else { acc }
            })
        };

        // The heuristic never changes by more than 1 per instruction, so f = steps + h never
        // decreases and thus the open set can be a simple bucket queue indexed by f.
        let mut buckets: Vec<Vec<([u16; MAX_ROBOTS], u16)>> = vec![vec![(start, 0)]];
        // Fewest instructions found so far to reach each state
        let mut best: FastHashMap<[u16; MAX_ROBOTS], u16> = FastHashMap::default();
        best.insert(start, 0);
        let mut f = heuristic(&start) as usize;
        if buckets.len() <= f {
            buckets.resize_with(f + 1, Vec::new);
            buckets[f].push((start, 0));
            buckets[0].clear();
        }

        while f < buckets.len() {
            let Some((state, steps)) = buckets[f].pop() else {
                f += 1;
                continue;
            };
            if best[&state] < steps {
                continue; // stale entry; a shorter path to this state was found later
            }
            if state[..n] == goal[..n] {
                return Ok(steps as u64);
            }

            for dir in 0..4 {
                let mut next_state = state;
                for (i, comp) in self.robots.iter().enumerate() {
                    next_state[i] = comp.next[state[i] as usize][dir];
                }
                let next_steps = steps + 1;
                if next_state == state {
                    continue;
                }
                let entry = best.entry(next_state).or_insert(u16::MAX);
                if next_steps < *entry {
                    *entry = next_steps;
                    let next_f = next_steps as usize + heuristic(&next_state) as usize;
                    if buckets.len() <= next_f {
                        buckets.resize_with(next_f + 1, Vec::new);
                    }
                    buckets[next_f].push((next_state, next_steps));
                }
            }
        }

        Err(AocError::NoSolution)
    }
}

struct InputData {
    regions: Vec<Region>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            regions: s
                .split("\n\n")
                .map(|line| line.parse())
                .collect::<Result<_, _>>()?,
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> Result<u64, AocError> {
        self.regions
            .iter()
            .try_fold(1, |acc, r| Ok(acc * r.fewest_instructions_individual()?))
    }

    fn solve_part2(&self) -> Result<u64, AocError> {
        self.regions
            .iter()
            .try_fold(1, |acc, r| Ok(acc * r.fewest_instructions_broadcast()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1().unwrap(), 48384);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2().unwrap(), 21 * 16 * 34);
    }
}
