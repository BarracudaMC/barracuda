//! Mechanics: brewing stand, potion recipes, ingredients.
//! net.minecraft.world.item.PotionItem / net.minecraft.world.level.block.BrewingStandBlock

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PotionType {
    Water,
    Regeneration,
    Swiftness,
    FireResistance,
    Poison,
    Healing,
    NightVision,
    Strength,
    Weakness,
    Slowness,
    TurtleMaster,
    SlowFalling,
    Harming,
    Invisibility,
    Leaping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PotionRecipe {
    pub input: PotionType,
    pub ingredient: u16,
    pub output: PotionType,
}

pub struct BrewingMechanic {
    pub recipes: Vec<PotionRecipe>,
}

impl BrewingMechanic {
    pub fn new() -> Self {
        Self {
            recipes: vec![
                // Awkward potion (base)
                PotionRecipe { input: PotionType::Water, ingredient: 1, output: PotionType::Regeneration },
                // Strength
                PotionRecipe { input: PotionType::Regeneration, ingredient: 2, output: PotionType::Strength },
                // Poison
                PotionRecipe { input: PotionType::Regeneration, ingredient: 3, output: PotionType::Poison },
                // Instant health
                PotionRecipe { input: PotionType::Water, ingredient: 4, output: PotionType::Healing },
                // Instant harm
                PotionRecipe { input: PotionType::Healing, ingredient: 5, output: PotionType::Harming },
                // Slow falling
                PotionRecipe { input: PotionType::Water, ingredient: 6, output: PotionType::SlowFalling },
            ],
        }
    }

    pub fn brew(&self, input: PotionType, ingredient: u16) -> Option<PotionType> {
        self.recipes.iter()
            .find(|r| r.input == input && r.ingredient == ingredient)
            .map(|r| r.output.clone())
    }
}

impl Default for BrewingMechanic {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brew_strength() {
        let b = BrewingMechanic::new();
        let result = b.brew(PotionType::Regeneration, 2);
        assert_eq!(result, Some(PotionType::Strength));
    }

    #[test]
    fn brew_unknown() {
        let b = BrewingMechanic::new();
        let result = b.brew(PotionType::Water, 999);
        assert_eq!(result, None);
    }
}
