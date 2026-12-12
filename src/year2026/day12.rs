//! # 2026 day 12 - Unfathomable Workshop
//!
//! Observations of input:
//! - All connections in both mundane and recursive maps are at the midpoint of each side (in
//!   recursive mode all rooms except the middle one are cut off in the outward direction in their
//!   respective mundane mode).
//! - Moving from the exit of one room to the entrance of another costs one step.
//!
//! A room at any expansion depth is represented by the shortest paths between its four doorways.
//! Expanding one level then means laying out the room's 19x19 recursive grid of child black boxes,
//! connecting their adjacent doorways (cost 1) and running Dijkstra between the four outer
//! doorways.
use crate::aoc_util::{
    error::{AocError, OptionExt},
    grid::Grid,
    hash::FastHashMap,
    point::Point,
};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
    str::FromStr,
};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

const RIGHT: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const UP: usize = 3;

type Dist = u64;
// Indexed by the two direction bits, i.e. (1 << from) | (1 << to).
type DoorMat = [Dist; 16];

const INF: Dist = Dist::MAX / 4;
const EXPANSIONS: usize = 8;

#[inline]
const fn doors(a: usize, b: usize) -> usize {
    (1 << a) | (1 << b)
}

fn dijkstra(adj: &[Vec<(usize, Dist)>], start: usize) -> Vec<Dist> {
    let mut dist = vec![INF; adj.len()];
    dist[start] = 0;
    let mut queue = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((steps, point))) = queue.pop() {
        if steps != dist[point] {
            continue;
        }
        for &(next, cost) in &adj[point] {
            let next_steps = steps + cost;
            if next_steps < dist[next] {
                dist[next] = next_steps;
                queue.push(Reverse((next_steps, next)));
            }
        }
    }
    dist
}

impl Grid<char> {
    fn mundane_bfs(&self) -> DoorMat {
        let mut edges = [INF; 16];
        let middle_x = self.x_max as i32 / 2;
        let middle_y = self.y_max as i32 / 2;
        // openings in order matching the direction indices
        let openings = [
            Point::new(self.x_max as i32 - 1, middle_y), // Right
            Point::new(middle_x, self.y_max as i32 - 1), // Down
            Point::new(0, middle_y),                     // Left
            Point::new(middle_x, 0),                     // Up
        ];
        for (i, start) in openings.iter().enumerate() {
            let mut queue = VecDeque::from([(*start, 0)]);
            let mut visited = Grid::new(self.x_max, self.y_max, &false);
            visited.set_point(start, true);
            while let Some((p, steps)) = queue.pop_front() {
                if let Some(j) = openings.iter().position(|x| *x == p)
                    && i != j
                {
                    edges[doors(i, j)] = steps;
                    edges[doors(j, i)] = steps;
                }
                for n in Point::NEIGHBORS_STRAIGHT
                    .iter()
                    .map(|d| *d + p)
                    .filter(|n| self.get_ref(n) == Some(&'.'))
                {
                    if let Some(v) = visited.get_ref(&n)
                        && !*v
                    {
                        visited.set_point(&n, true);
                        queue.push_back((n, steps + 1));
                    }
                }
            }
        }

        edges
    }
}

/// Compute the door-to-door distances of a room deployed in recursive mode, given the distance
/// tables of all room types at the previous expansion depth.
fn combine(recursive: &Grid<char>, child: &FastHashMap<char, DoorMat>) -> DoorMat {
    let n = recursive.x_max;
    let middle = n / 2;
    let node = |x: usize, y: usize, door: usize| ((y * n + x) << 2) | door;
    let mut adjacency: Vec<Vec<(usize, Dist)>> = vec![Vec::new(); n * n * 4];

    for y in 0..n {
        for x in 0..n {
            let child_doors = child[&recursive.elements[y * n + x]];
            for a in 0..4 {
                for b in (a + 1)..4 {
                    let steps = child_doors[doors(a, b)];
                    if steps < INF {
                        adjacency[node(x, y, a)].push((node(x, y, b), steps));
                        adjacency[node(x, y, b)].push((node(x, y, a), steps));
                    }
                }
            }
            if x + 1 < n {
                let left = node(x, y, RIGHT);
                let right = node(x + 1, y, LEFT);
                adjacency[left].push((right, 1));
                adjacency[right].push((left, 1));
            }
            if y + 1 < n {
                let upper = node(x, y, DOWN);
                let lower = node(x, y + 1, UP);
                adjacency[upper].push((lower, 1));
                adjacency[lower].push((upper, 1));
            }
        }
    }

    // Only the middle room on each outer side has an opening to the outside; all other outward
    // doorways are sealed by the outer wall.
    let terminals = [
        node(n - 1, middle, RIGHT),
        node(middle, n - 1, DOWN),
        node(0, middle, LEFT),
        node(middle, 0, UP),
    ];

    let mut result = [INF; 16];
    for (from, &start) in terminals.iter().enumerate() {
        let dist = dijkstra(&adjacency, start);
        for (to, &target) in terminals.iter().enumerate() {
            result[doors(from, to)] = dist[target];
        }
    }
    result
}

struct Room {
    name: char,
    recursive: Grid<char>,
    mundane: DoorMat,
}

impl FromStr for Room {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split("\n\n");
        let name = parts.next().ctx("room id missing")?;
        let recursive = Grid::parse(parts.next().ctx("recursive grid missing")?);
        let mundane_grid = Grid::parse(parts.next().ctx("mundane grid missing")?);
        Ok(Self {
            name: name.chars().nth(6).ctx("invalid room id")?,
            recursive,
            mundane: mundane_grid.mundane_bfs(),
        })
    }
}

struct InputData {
    rooms: FastHashMap<char, Room>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rooms: Vec<Room> = s
            .split("\n\n\n")
            .map(|chunk| chunk.parse())
            .collect::<Result<_, _>>()?;
        Ok(Self {
            rooms: rooms.into_iter().map(|r| (r.name, r)).collect(),
        })
    }
}

impl InputData {
    fn solve_part1(&self) -> Dist {
        let mut doors_by_room: FastHashMap<char, DoorMat> = self
            .rooms
            .iter()
            .map(|(name, room)| (*name, room.mundane))
            .collect();

        // D0 is mundane mode; D1 is the initial recursive deployment of room T. The puzzle asks
        // for eight recursive expansions on top of that, i.e. D9.
        for _ in 0..=EXPANSIONS {
            let next: FastHashMap<char, DoorMat> = self
                .rooms
                .iter()
                .map(|(name, room)| (*name, combine(&room.recursive, &doors_by_room)))
                .collect();
            doors_by_room = next;
        }

        doors_by_room[&'T'][doors(RIGHT, LEFT)]
    }

    fn solve_part2(&self) -> &'static str {
        "-"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 19472200);
    }
}
