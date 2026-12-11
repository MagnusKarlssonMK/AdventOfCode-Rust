//! # 2021 day 12 - Passage Pathing
//!
//! Represent the nodes in binary format as indexes to avoid string juggling, and a much faster
//! solution by using bitmasks for the edges in the graph. The graph is then traversed with a
//! fairly standard memoized DFS, with the addition of a bool for keeping track of any revisited
//! small cave for part 2.
use crate::aoc_util::{error::AocError, hash::FastHashMap};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    Ok((
        solution_data.solve_part1().to_string(),
        solution_data.solve_part2().to_string(),
    ))
}

const START_IDX: usize = 0;
const END_IDX: usize = 1;
const INITIAL_SMALL_CAVES: u32 = (1 << START_IDX) | (1 << END_IDX);

#[derive(Debug)]
struct InputData {
    graph: Vec<u32>,
    small_caves: u32,
}

/// Looks up a cave name, assigning the next index to new names. Edges are stored as u32 bitmasks,
/// so a 33rd cave cannot be represented.
fn node_id(
    name: &str,
    ids: &mut FastHashMap<String, usize>,
    graph: &mut Vec<u32>,
    small_caves: &mut u32,
) -> Result<usize, AocError> {
    if let Some(&id) = ids.get(name) {
        return Ok(id);
    }
    if name.is_empty() {
        return Err(AocError::Invalid("empty cave name".to_string()));
    }
    let is_small = if name.chars().all(|c| c.is_lowercase()) {
        true
    } else if name.chars().any(|c| c.is_lowercase()) {
        return Err(AocError::Invalid(format!("invalid node name: {name}")));
    } else {
        false
    };
    let id = ids.len();
    if id >= u32::BITS as usize {
        return Err(AocError::Invalid("too many nodes".to_string()));
    }
    if is_small {
        *small_caves |= 1 << id;
    }
    ids.insert(name.to_string(), id);
    graph.push(0);
    Ok(id)
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Reserve indexes 0 and 1 for "start" and "end"; the remaining caves are numbered in the
        // order they are first seen. Edges leading back to start or out of end are dropped.
        let mut ids = FastHashMap::default();
        ids.extend([
            ("start".to_string(), START_IDX),
            ("end".to_string(), END_IDX),
        ]);
        let mut graph = vec![0u32; 2];
        let mut small_caves = INITIAL_SMALL_CAVES;
        for line in s.lines() {
            let (left, right) = line
                .split_once('-')
                .ok_or_else(|| AocError::Invalid(format!("invalid line: {line}")))?;
            let a = node_id(left, &mut ids, &mut graph, &mut small_caves)?;
            let b = node_id(right, &mut ids, &mut graph, &mut small_caves)?;
            if a != END_IDX && b != START_IDX {
                graph[a] |= 1 << b;
            }
            if a != START_IDX && b != END_IDX {
                graph[b] |= 1 << a;
            }
        }
        // Without this restriction two large caves could be traversed back and forth forever,
        // giving the puzzle infinitely many paths.
        for (i, edges) in graph.iter().enumerate().skip(2) {
            if small_caves & (1 << i) == 0 && edges & !small_caves != 0 {
                return Err(AocError::Invalid(
                    "direct connection between two large caves".to_string(),
                ));
            }
        }
        Ok(Self { graph, small_caves })
    }
}

impl InputData {
    fn walk(
        &self,
        node: usize,
        visited: u32,
        can_revisit_small: bool,
        memo: &mut FastHashMap<(usize, u32, bool), usize>,
    ) -> usize {
        if node == END_IDX {
            return 1;
        }
        let key = (node, visited, can_revisit_small);
        if let Some(&v) = memo.get(&key) {
            return v;
        }
        let node_val = 1 << node;
        // Only small caves matter for the visit restriction, so large caves are left out of the
        // memo key state.
        let new_visited = if node_val & self.small_caves != 0 {
            visited | node_val
        } else {
            visited
        };
        let mut result = 0;
        for new_node in
            (0..self.graph[node].bit_width() as usize).filter(|x| (self.graph[node] >> *x) & 1 > 0)
        {
            if node_val & self.small_caves == 0 || node_val & visited == 0 {
                result += self.walk(new_node, new_visited, can_revisit_small, memo);
            } else if can_revisit_small {
                result += self.walk(new_node, new_visited, false, memo);
            }
        }
        memo.insert(key, result);
        result
    }

    fn solve_part1(&self) -> usize {
        self.walk(START_IDX, 0, false, &mut FastHashMap::default())
    }

    fn solve_part2(&self) -> usize {
        self.walk(START_IDX, 0, true, &mut FastHashMap::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "start-A
start-b
A-c
A-b
b-d
A-end
b-end";

    const TEST_OFFICIAL_2: &str = "dc-end
HN-start
start-kj
dc-start
dc-HN
LN-dc
HN-end
kj-sa
kj-HN
kj-dc";

    const TEST_CUSTOM_1: &str = "start-A
A-B
B-end";

    #[test]
    fn part1_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 10);
    }

    #[test]
    fn part2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        assert_eq!(solution_data.solve_part2(), 36);
    }

    #[test]
    fn parts1_2_official_2() {
        let solution_data: InputData = TEST_OFFICIAL_2.parse().unwrap();
        assert_eq!(solution_data.solve_part1(), 19);
        assert_eq!(solution_data.solve_part2(), 103);
    }

    #[test]
    fn connecting_large_nodes() {
        let err = TEST_CUSTOM_1.parse::<InputData>().unwrap_err();
        assert!(matches!(err, AocError::Invalid(_)));
    }

    #[test]
    fn parser_invalid_input() {
        for input in ["startA", "-end", "start-", "start-aB"] {
            assert!(
                input.parse::<InputData>().is_err(),
                "expected error for {input:?}"
            );
        }
    }
}
