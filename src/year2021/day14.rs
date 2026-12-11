//! # 2021 day 14 - Extended Polymerization
//!
//! Rather than storing the actual developed string, store the developed polymer as a hashmap of
//! pairs with a counter. For every step, expand each pair into two new pairs and inherit the
//! counter value for both.
//!
//! Part 1 scores the polymer after 10 steps and Part 2 after 40, and both counts come out of the
//! same loop. Scoring counts the leading element of every pair, which leaves out the polymer's
//! final element because it only ever appears as the second element of the last pair; insertion
//! never modifies it, so it is added back by hand at the end.
use crate::aoc_util::{
    error::{AocError, OptionExt},
    hash::FastHashMap,
};
use std::str::FromStr;

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve()?;
    Ok((p1.to_string(), p2.to_string()))
}

const P1_NBR_STEPS: usize = 10;
const P2_NBR_STEPS: usize = 40;

fn parse_template(s: &str) -> Result<Vec<u8>, AocError> {
    s.bytes()
        .map(|b| {
            if b.is_ascii_uppercase() {
                Ok(b)
            } else {
                Err(AocError::Invalid(format!(
                    "invalid character in template: {}",
                    b as char
                )))
            }
        })
        .collect()
}

fn parse_pair(s: &str) -> Result<(u8, u8), AocError> {
    match s.as_bytes() {
        [a, b] if a.is_ascii_uppercase() && b.is_ascii_uppercase() => Ok((*a, *b)),
        _ => Err(AocError::Invalid(format!("invalid pair: {s}"))),
    }
}

fn parse_insert(s: &str) -> Result<u8, AocError> {
    match s.as_bytes() {
        [c] if c.is_ascii_uppercase() => Ok(*c),
        _ => Err(AocError::Invalid(format!("invalid insertion: {s}"))),
    }
}

fn parse_rule(s: &str) -> Result<((u8, u8), u8), AocError> {
    let (left, right) = s.split_once(" -> ").ctx(format!("invalid rule: {s}"))?;
    Ok((parse_pair(left)?, parse_insert(right)?))
}

struct InputData {
    polymer_template: Vec<u8>,
    rules: FastHashMap<(u8, u8), u8>,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (t, r) = s.split_once("\n\n").ctx("block separator missing")?;
        let polymer_template = parse_template(t)?;
        let rules: FastHashMap<_, _> = r.lines().map(parse_rule).collect::<Result<_, _>>()?;
        if polymer_template.is_empty() || rules.is_empty() {
            Err(AocError::Invalid("missing rules or template".to_string()))
        } else {
            Ok(Self {
                polymer_template,
                rules,
            })
        }
    }
}

impl InputData {
    fn get_score(&self, counts: &FastHashMap<(u8, u8), u64>) -> u64 {
        let mut result: FastHashMap<u8, u64> = FastHashMap::default();
        for ((c1, _), n) in counts {
            result.entry(*c1).and_modify(|v| *v += *n).or_insert(*n);
        }
        result
            .entry(
                *self
                    .polymer_template
                    .last()
                    .expect("template cannot be empty"),
            )
            .and_modify(|v| *v += 1)
            .or_insert(1);
        let max = result.values().max().expect("counter cannot be empty");
        let min = result.values().min().expect("counter cannot be empty");
        max - min
    }

    fn solve(&self) -> Result<(u64, u64), AocError> {
        let mut pair_count: FastHashMap<(u8, u8), u64> = FastHashMap::default();
        for pair in self.polymer_template.windows(2) {
            pair_count
                .entry((pair[0], pair[1]))
                .and_modify(|v| *v += 1)
                .or_insert(1u64);
        }
        let mut p1 = 0;

        for step in 0..P2_NBR_STEPS {
            if step == P1_NBR_STEPS {
                p1 = self.get_score(&pair_count);
            }
            let mut new_counts: FastHashMap<(u8, u8), u64> = FastHashMap::default();
            for (k, count) in &pair_count {
                let insert = self.rules.get(k).ok_or(AocError::NoSolution)?;
                let (c1, c2) = k;
                new_counts
                    .entry((*c1, *insert))
                    .and_modify(|v| *v += count)
                    .or_insert(*count);
                new_counts
                    .entry((*insert, *c2))
                    .and_modify(|v| *v += count)
                    .or_insert(*count);
            }
            pair_count = new_counts;
        }
        Ok((p1, self.get_score(&pair_count)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_OFFICIAL_1: &str = "NNCB

CH -> B
HH -> N
CB -> H
NH -> C
HB -> C
HC -> B
HN -> C
NN -> C
BH -> H
NC -> B
NB -> B
BN -> B
BB -> N
BC -> B
CC -> N
CN -> C";

    const TEST_CUSTOM_1: &str = "ABAB

AA -> A
AB -> A
BA -> A
BB -> A";

    #[test]
    fn parts1_2_official_1() {
        let solution_data: InputData = TEST_OFFICIAL_1.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 1588);
        assert_eq!(p2, 2188189693529);
    }

    #[test]
    fn parts1_2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 3069);
        assert_eq!(p2, 3298534883325);
    }

    #[test]
    fn parser_invalid_input() {
        for input in [
            "NNCB\nCH -> B",    // missing block separator
            "NN1B\n\nCH -> B",  // invalid template element
            "NNCB\n\nCHB",      // missing arrow
            "NNCB\n\nC -> B",   // short pair
            "NNCB\n\nCHH -> B", // long pair
            "NNCB\n\nCH -> BB", // long insertion
            "NNCB\n\nCh -> B",  // lowercase element
            "\n\nCH -> B",      // empty template
            "NNCB\n\n",         // empty rules
        ] {
            assert!(
                input.parse::<InputData>().is_err(),
                "expected error for {input:?}"
            );
        }
    }

    #[test]
    fn missing_rule_has_no_solution() {
        let solution_data: InputData = "AB\n\nAA -> A".parse().unwrap();
        assert_eq!(solution_data.solve(), Err(AocError::NoSolution));
    }
}
