//! # 2015 day 21 - RPG Simulator 20XX
use crate::aoc_util::error::{AocError, OptionExt};
use std::{ops::Add, str::FromStr};

pub fn solve(input: &str) -> Result<(String, String), AocError> {
    let solution_data: InputData = input.parse()?;
    let (p1, p2) = solution_data.solve()?;
    Ok((p1.to_string(), p2.to_string()))
}

#[derive(Clone, Copy)]
struct Item {
    cost: u32,
    damage: u32,
    armor: u32,
}

impl Add for Item {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            cost: self.cost + rhs.cost,
            damage: self.damage + rhs.damage,
            armor: self.armor + rhs.armor,
        }
    }
}

const PLAYER_HP: u32 = 100;

const WEAPONS: [Item; 5] = [
    Item {
        cost: 8,
        damage: 4,
        armor: 0,
    },
    Item {
        cost: 10,
        damage: 5,
        armor: 0,
    },
    Item {
        cost: 25,
        damage: 6,
        armor: 0,
    },
    Item {
        cost: 40,
        damage: 7,
        armor: 0,
    },
    Item {
        cost: 74,
        damage: 8,
        armor: 0,
    },
];

const ARMOR: [Item; 5] = [
    Item {
        cost: 13,
        damage: 0,
        armor: 1,
    },
    Item {
        cost: 31,
        damage: 0,
        armor: 2,
    },
    Item {
        cost: 53,
        damage: 0,
        armor: 3,
    },
    Item {
        cost: 75,
        damage: 0,
        armor: 4,
    },
    Item {
        cost: 102,
        damage: 0,
        armor: 5,
    },
];

const RINGS: [Item; 6] = [
    Item {
        cost: 25,
        damage: 1,
        armor: 0,
    },
    Item {
        cost: 50,
        damage: 2,
        armor: 0,
    },
    Item {
        cost: 100,
        damage: 3,
        armor: 0,
    },
    Item {
        cost: 20,
        damage: 0,
        armor: 1,
    },
    Item {
        cost: 40,
        damage: 0,
        armor: 2,
    },
    Item {
        cost: 80,
        damage: 0,
        armor: 3,
    },
];

const NO_ITEM: Item = Item {
    cost: 0,
    damage: 0,
    armor: 0,
};

fn ring_bundles() -> impl Iterator<Item = Item> {
    std::iter::once(NO_ITEM).chain(RINGS).chain(
        (0..RINGS.len()).flat_map(|i| ((i + 1)..RINGS.len()).map(move |j| RINGS[i] + RINGS[j])),
    )
}

fn get_item_bundles() -> impl Iterator<Item = Item> {
    WEAPONS.into_iter().flat_map(|weapon| {
        std::iter::once(NO_ITEM)
            .chain(ARMOR)
            .flat_map(move |armor| ring_bundles().map(move |ring| weapon + armor + ring))
    })
}

struct InputData {
    hit_points: u32,
    damage: u32,
    armor: u32,
}

impl FromStr for InputData {
    type Err = AocError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let hit_points = lines
            .next()
            .ctx("hp missing")?
            .strip_prefix("Hit Points: ")
            .ctx("invalid hit points")?
            .parse()?;
        let damage = lines
            .next()
            .ctx("damage missing")?
            .strip_prefix("Damage: ")
            .ctx("invalid damage")?
            .parse()?;
        let armor = lines
            .next()
            .ctx("armor missing")?
            .strip_prefix("Armor: ")
            .ctx("invalid armor")?
            .parse()?;
        Ok(Self {
            hit_points,
            damage,
            armor,
        })
    }
}

impl InputData {
    /// Returns whether this loadout beats the boss. The player strikes first, so a draw counts as
    /// a win for the player.
    fn player_wins(&self, item: Item) -> bool {
        let player_dmg = item.damage.saturating_sub(self.armor).max(1);
        let player_wins = self.hit_points.div_ceil(player_dmg);
        let boss_dmg = self.damage.saturating_sub(item.armor).max(1);
        let boss_wins = PLAYER_HP.div_ceil(boss_dmg);
        player_wins <= boss_wins
    }

    fn solve(&self) -> Result<(u32, u32), AocError> {
        let mut p1: Option<u32> = None;
        let mut p2: Option<u32> = None;
        for bundle in get_item_bundles() {
            if self.player_wins(bundle) {
                if let Some(v) = p1 {
                    p1 = Some(v.min(bundle.cost));
                } else {
                    p1 = Some(bundle.cost);
                }
            } else if let Some(v) = p2 {
                p2 = Some(v.max(bundle.cost));
            } else {
                p2 = Some(bundle.cost);
            }
        }
        Ok((
            p1.ok_or(AocError::NoSolution)?,
            p2.ok_or(AocError::NoSolution)?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_CUSTOM_1: &str = "Hit Points: 40
Damage: 9
Armor: 7";

    const TEST_CUSTOM_2: &str = "Hit Points: 21
Damage: 10
Armor: 7";

    const TEST_CUSTOM_3: &str = "Hit Points: 35
Damage: 11
Armor: 8";

    /// Player always wins
    const TEST_CUSTOM_4: &str = "Hit Points: 1
Damage: 0
Armor: 0";

    /// Boss always wins
    const TEST_CUSTOM_5: &str = "Hit Points: 1000
Damage: 100
Armor: 100";

    // Note: there is no useful test example in the puzzle description.

    #[test]
    fn part1_2_custom_1() {
        let solution_data: InputData = TEST_CUSTOM_1.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 143);
        assert_eq!(p2, 243);
    }

    #[test]
    fn part1_2_custom_2() {
        let solution_data: InputData = TEST_CUSTOM_2.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 103);
        assert_eq!(p2, 235);
    }

    #[test]
    fn part1_2_custom_3() {
        let solution_data: InputData = TEST_CUSTOM_3.parse().unwrap();
        let (p1, p2) = solution_data.solve().unwrap();
        assert_eq!(p1, 180);
        assert_eq!(p2, 307);
    }

    #[test]
    fn part1_2_custom_4() {
        let solution_data: InputData = TEST_CUSTOM_4.parse().unwrap();
        // Boss can't win - part 2 fails
        let err = solution_data.solve();
        assert_eq!(err, Err(AocError::NoSolution));
    }

    #[test]
    fn part1_2_custom_5() {
        let solution_data: InputData = TEST_CUSTOM_5.parse().unwrap();
        // Player can't win - part 1 fails
        let err = solution_data.solve();
        assert_eq!(err, Err(AocError::NoSolution));
    }
}
