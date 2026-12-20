//! Mechanics: advancements criteria and rewards.
//! net.minecraft.world.advancement.*

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdvancementCriterion {
    MineBlock(u16),
    KillEntity(u32),
    PlayerKilledEntity(u32),
    BreedEntity(u32),
    FishCaught,
    ItemObtained(u16),
    DimensionEntered(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AdvancementReward {
    Experience(u32),
    Recipe(String),
    Nothing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Advancement {
    pub id: String,
    pub title: String,
    pub criteria: Vec<AdvancementCriterion>,
    pub reward: AdvancementReward,
    pub hidden: bool,
}

pub struct AdvancementsMechanic {
    pub advancements: Vec<Advancement>,
    pub completed: Vec<String>,
}

impl AdvancementsMechanic {
    pub fn new() -> Self {
        Self {
            advancements: vec![
                Advancement {
                    id: "minecraft:mine_stone".to_string(),
                    title: "Stone Age".to_string(),
                    criteria: vec![AdvancementCriterion::MineBlock(1)],
                    reward: AdvancementReward::Nothing,
                    hidden: false,
                },
                Advancement {
                    id: "minecraft:kill_zombie".to_string(),
                    title: "Monster Hunter".to_string(),
                    criteria: vec![AdvancementCriterion::KillEntity(1)],
                    reward: AdvancementReward::Experience(10),
                    hidden: false,
                },
            ],
            completed: Vec::new(),
        }
    }

    pub fn check_criterion(&mut self, criterion: &AdvancementCriterion) {
        for advancement in &self.advancements {
            if !self.completed.contains(&advancement.id) {
                if advancement.criteria.iter().any(|c| c == criterion) {
                    self.completed.push(advancement.id.clone());
                }
            }
        }
    }

    pub fn is_completed(&self, id: &str) -> bool {
        self.completed.contains(&id.to_string())
    }
}

impl Default for AdvancementsMechanic {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn advancement_completed() {
        let mut a = AdvancementsMechanic::new();
        assert!(!a.is_completed("minecraft:mine_stone"));
        a.check_criterion(&AdvancementCriterion::MineBlock(1));
        assert!(a.is_completed("minecraft:mine_stone"));
    }
}
