//! Mechanics: player statistics.
//! net.minecraft.world.entity.player.Stats

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StatType {
    MineBlock(u16),
    CraftItem(u16),
    UseItem(u16),
    BreakItem(u16),
    KillEntity(u32),
    KillEntityByPlayer(u32),
    Deaths,
    DistanceWalked(i32),
    DistanceFlown(i32),
    DistanceSwum(i32),
    DistanceFallen(i32),
    Jumps,
    Shots,
    FishCaught,
    ItemsDropped,
    ItemsPickedUp,
}

pub struct StatisticsMechanic {
    stats: HashMap<StatType, u32>,
}

impl StatisticsMechanic {
    pub fn new() -> Self {
        Self { stats: HashMap::new() }
    }

    pub fn increment(&mut self, stat: StatType, amount: u32) {
        *self.stats.entry(stat).or_insert(0) += amount;
    }

    pub fn get(&self, stat: StatType) -> u32 {
        self.stats.get(&stat).copied().unwrap_or(0)
    }
}

impl Default for StatisticsMechanic {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn statistics_increment() {
        let mut s = StatisticsMechanic::new();
        s.increment(StatType::MineBlock(1), 5);
        assert_eq!(s.get(StatType::MineBlock(1)), 5);
    }
}
