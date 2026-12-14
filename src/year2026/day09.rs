//! # 2026 day 9 - Peaceful Parlor
//!
//! Represents the tiles in binary 4-bit coding for the direction it connects to. For part 1,
//! simply traverse the grid repeatedly, repairing tiles with two blocked neighbors, until no
//! further changes are made.
//!
//! For part 2, the refined grid is converted into an edge-based model where every tile must end
//! up with exactly two connected edges. Starting from the edges that are already known, the
//! remaining unknown edges are resolved by repeatedly applying the degree-2 rule and a union-find
//! check that rejects any edge which would close a loop before all tiles are included. Any
//! ambiguity left after that is settled by a simple backtracking search, yielding the single
//! closed loop through every non-obstructed tile.
use crate::aoc_util::{error::AocError, grid::Grid, point::Point};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve()?;
    Ok((p1.to_string(), p2.to_string()))
}

const EDGE_MASK: u8 = 0b1111;

const EDGE_RIGHT: u8 = 0b0001;
const EDGE_DOWN: u8 = 0b0010;
const EDGE_LEFT: u8 = 0b0100;
const EDGE_UP: u8 = 0b1000;

const SHAPE_OBSTRUCTED: u8 = 0b0000;
const SHAPE_DAMAGED: u8 = 0b1111;
const SHAPE_UP_DOWN: u8 = EDGE_UP | EDGE_DOWN;
const SHAPE_LEFT_RIGHT: u8 = EDGE_LEFT | EDGE_RIGHT;
const SHAPE_RIGHT_DOWN: u8 = EDGE_RIGHT | EDGE_DOWN;
const SHAPE_LEFT_DOWN: u8 = EDGE_LEFT | EDGE_DOWN;
const SHAPE_UP_RIGHT: u8 = EDGE_UP | EDGE_RIGHT;
const SHAPE_UP_LEFT: u8 = EDGE_UP | EDGE_LEFT;

const EDGE_DIRECTIONS: [(u8, Point); 4] = [
    (EDGE_RIGHT, Point::RIGHT),
    (EDGE_DOWN, Point::DOWN),
    (EDGE_LEFT, Point::LEFT),
    (EDGE_UP, Point::UP),
];

fn print_time(shape: &u8, p: &Point) -> u64 {
    let position_factor = 1 + p.y as u64 + 1000 * p.x as u64;
    let base_cost = match *shape {
        SHAPE_UP_DOWN => 2,
        SHAPE_LEFT_RIGHT => 3,
        SHAPE_RIGHT_DOWN => 5,
        SHAPE_LEFT_DOWN => 7,
        SHAPE_UP_RIGHT => 11,
        SHAPE_UP_LEFT => 13,
        _ => 0,
    };
    base_cost * position_factor
}

/// Whether a tile/edge connects in a direction, is blocked, or not yet known.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EdgeState {
    Blocked,
    Connects,
    Unknown,
}

impl EdgeState {
    fn determine(edge: u8, shape: u8) -> Self {
        if shape == SHAPE_DAMAGED {
            Self::Unknown
        } else if shape & (edge << 2 | edge >> 2) > 0 {
            // Note: rotate 2 steps to get the opposite direction. Shape is guaranteed to be empty
            // above 4 first bits, so no need to 'and' the left shift with mask.
            Self::Connects
        } else {
            Self::Blocked
        }
    }
}

fn determine_shape(blocked: u8, connected: u8) -> Option<u8> {
    let nbr_blocked = blocked.count_ones();
    let nbr_connected = connected.count_ones();
    if nbr_blocked > 2 {
        Some(SHAPE_OBSTRUCTED)
    } else if nbr_blocked == 2 {
        Some(!blocked & EDGE_MASK)
    } else if nbr_connected == 2 {
        Some(connected)
    } else {
        let open = (!blocked & EDGE_MASK) | connected;
        if open.count_ones() == 2 {
            Some(open)
        } else {
            None
        }
    }
}

impl Grid<u8> {
    /// Repairs the damaged tiles where the shape can be directly determined for Part 1.
    fn refine(&mut self) {
        let mut modified = true;
        while modified {
            modified = false;
            for i in 0..self.elements.len() {
                if self.elements[i] != SHAPE_DAMAGED {
                    continue;
                }
                let p = self.get_point(i);
                let mut blocked = 0u8;
                let mut connected = 0u8;
                for (e, d) in EDGE_DIRECTIONS {
                    if let Some(ns) = self.get_ref(&(p + d)) {
                        match EdgeState::determine(e, *ns) {
                            EdgeState::Blocked => blocked += e,
                            EdgeState::Connects => connected += e,
                            EdgeState::Unknown => (),
                        }
                    } else {
                        blocked += e;
                    }
                }
                if let Some(new_shape) = determine_shape(blocked, connected) {
                    self.set_point(&p, new_shape);
                    modified = true;
                }
            }
        }
    }
}

/// Part 2 solver - takes the refined grid from part 1, and finds the single closed loop through
/// all non-obstructed tiles. Every tile has up to two edges stored in `edges` (right at `2 * i`,
/// down at `2 * i + 1`). Remaining damaged tiles are resolved by propagating the degree-2 rule
/// together with "no premature loop closing", with branching as fallback.
///
/// Basically a copy of the grid class and then adding a "free" counter...
struct LoopSolver {
    w: usize,
    h: usize,
    cells: Vec<u8>,
    free: usize,
}

impl LoopSolver {
    fn new(grid: &Grid<u8>) -> Self {
        Self {
            w: grid.x_max,
            h: grid.y_max,
            cells: grid.elements.clone(),
            free: grid
                .elements
                .iter()
                .filter(|&&c| c != SHAPE_OBSTRUCTED)
                .count(),
        }
    }

    /// Returns (edge index, neighbor index) of cell `i` in direction `d` (bit number of CONN_*)
    #[inline]
    fn edge(&self, i: usize, d: usize) -> Option<(usize, usize)> {
        let (x, y) = (i % self.w, i / self.w);
        match d {
            0 => (x + 1 < self.w).then(|| (2 * i, i + 1)),
            1 => (y + 1 < self.h).then(|| (2 * i + 1, i + self.w)),
            2 => (x > 0).then(|| (2 * (i - 1), i - 1)),
            _ => (y > 0).then(|| (2 * (i - self.w) + 1, i - self.w)),
        }
    }

    fn initial_edges(&self) -> Vec<EdgeState> {
        // Edges that would leave the grid never exist and stay EDGE_NO.
        let mut edges = vec![EdgeState::Blocked; 2 * self.cells.len()];
        for i in 0..self.cells.len() {
            for d in 0..4 {
                let Some((e, j)) = self.edge(i, d) else {
                    continue;
                };
                let (a, b) = (self.cells[i], self.cells[j]);
                edges[e] = EdgeState::Unknown;
                if a == SHAPE_OBSTRUCTED || b == SHAPE_OBSTRUCTED {
                    edges[e] = EdgeState::Blocked;
                } else if a != SHAPE_DAMAGED {
                    edges[e] = if a & (1 << d) != 0 {
                        EdgeState::Connects
                    } else {
                        EdgeState::Blocked
                    };
                } else if b != SHAPE_DAMAGED {
                    edges[e] = if b & (1 << ((d + 2) % 4)) != 0 {
                        EdgeState::Connects
                    } else {
                        EdgeState::Blocked
                    };
                }
            }
        }
        edges
    }

    fn shape(&self, edges: &[EdgeState], i: usize) -> u8 {
        if self.cells[i] == SHAPE_OBSTRUCTED {
            return SHAPE_OBSTRUCTED;
        }
        (0..4)
            .filter(|&d| {
                self.edge(i, d)
                    .is_some_and(|(e, _)| edges[e] == EdgeState::Connects)
            })
            .fold(0, |acc, d| acc | (1 << d))
    }

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }

    fn propagate(&self, edges: &mut [EdgeState]) -> bool {
        loop {
            let mut changed = false;
            for i in 0..self.cells.len() {
                if self.cells[i] == SHAPE_OBSTRUCTED {
                    continue;
                }
                let (mut yes, mut unknown) = (0, 0);
                for d in 0..4 {
                    if let Some((e, _)) = self.edge(i, d) {
                        match edges[e] {
                            EdgeState::Connects => yes += 1,
                            EdgeState::Unknown => unknown += 1,
                            EdgeState::Blocked => (),
                        }
                    }
                }
                if yes > 2 || yes + unknown < 2 {
                    return false;
                }
                if unknown > 0 && (yes == 2 || yes + unknown == 2) {
                    let new_state = if yes == 2 {
                        EdgeState::Blocked
                    } else {
                        EdgeState::Connects
                    };
                    for d in 0..4 {
                        if let Some((e, _)) = self.edge(i, d)
                            && edges[e] == EdgeState::Unknown
                        {
                            edges[e] = new_state;
                        }
                    }
                    changed = true;
                }
            }
            // Loop check: joined components must not close prematurely.
            let mut parent: Vec<_> = (0..self.cells.len()).collect();
            let mut size = vec![1usize; self.cells.len()];
            for i in 0..self.cells.len() {
                for d in 0..2 {
                    let e = 2 * i + d;
                    if edges[e] != EdgeState::Connects {
                        continue;
                    }
                    let j = if d == 0 { i + 1 } else { i + self.w };
                    let (ra, rb) = (Self::find(&mut parent, i), Self::find(&mut parent, j));
                    if ra == rb {
                        if size[ra] != self.free {
                            return false;
                        }
                    } else {
                        parent[ra] = rb;
                        size[rb] += size[ra];
                    }
                }
            }
            for i in 0..self.cells.len() {
                for d in 0..2 {
                    let e = 2 * i + d;
                    if edges[e] != EdgeState::Unknown {
                        continue;
                    }
                    let j = if d == 0 { i + 1 } else { i + self.w };
                    let (ra, rb) = (Self::find(&mut parent, i), Self::find(&mut parent, j));
                    if ra == rb && size[ra] != self.free {
                        edges[e] = EdgeState::Blocked;
                        changed = true;
                    }
                }
            }
            if !changed {
                return true;
            }
        }
    }

    fn solve(&self, mut edges: Vec<EdgeState>) -> Option<Vec<EdgeState>> {
        if !self.propagate(&mut edges) {
            return None;
        }
        let Some(e) = edges.iter().position(|&s| s == EdgeState::Unknown) else {
            return Some(edges);
        };
        for choice in [EdgeState::Connects, EdgeState::Blocked] {
            let mut next = edges.clone();
            next[e] = choice;
            if let Some(result) = self.solve(next) {
                return Some(result);
            }
        }
        None
    }
}

struct InputData {
    grid: Grid<u8>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_shape(c: &char) -> Result<u8, AocError> {
            match c {
                '#' => Ok(SHAPE_OBSTRUCTED),
                '.' => Ok(SHAPE_DAMAGED),
                '|' => Ok(SHAPE_UP_DOWN),
                '-' => Ok(SHAPE_LEFT_RIGHT),
                'F' => Ok(SHAPE_RIGHT_DOWN),
                '7' => Ok(SHAPE_LEFT_DOWN),
                'L' => Ok(SHAPE_UP_RIGHT),
                'J' => Ok(SHAPE_UP_LEFT),
                _ => Err(AocError::Invalid(format!("invalid shape: {c}"))),
            }
        }
        Ok(Self {
            grid: Grid::parse(s).try_map(parse_shape)?,
        })
    }
}

impl InputData {
    fn solve(&self) -> Result<(u64, u64), AocError> {
        let mut r = self.grid.clone();
        r.refine();
        let p1 = r
            .enumerate_points()
            .fold(0, |acc, (p, s)| acc + print_time(s, &p));

        let solver = LoopSolver::new(&r);
        let Some(edges) = solver.solve(solver.initial_edges()) else {
            return Err(AocError::NoSolution);
        };
        let p2 = r
            .enumerate_points()
            .enumerate()
            .fold(0, |acc, (i, (p, _))| {
                let shape = solver.shape(&edges, i);
                acc + print_time(&shape, &p)
            });
        Ok((p1, p2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const TEST_OFFICIAL_2: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn parts1_2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 290521);
        assert_eq!(p2, 662985);
    }

    #[test]
    fn parts1_2_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 1853455);
        assert_eq!(p2, 2663193);
    }
}
