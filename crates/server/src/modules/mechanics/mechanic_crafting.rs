//! Mechanics: crafting recipes (shaped, shapeless, furnace, blast, smoker, campfire, stonecutter).
//! net.minecraft.world.item.crafting.*

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub recipe_type: RecipeType,
    pub ingredients: Vec<u16>,
    pub result: u16,
    pub result_count: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecipeType {
    Shaped,
    Shapeless,
    Furnace,
    BlastFurnace,
    Smoker,
    Campfire,
    Stonecutter,
}

pub struct CraftingMechanic {
    recipes: HashMap<String, Recipe>,
}

impl CraftingMechanic {
    pub fn new() -> Self {
        Self { recipes: HashMap::new() }
    }

    pub fn register_recipe(&mut self, recipe: Recipe) {
        self.recipes.insert(recipe.id.clone(), recipe);
    }

    pub fn find_recipe(&self, ingredients: &[u16]) -> Option<&Recipe> {
        self.recipes.values().find(|r| {
            r.ingredients.len() == ingredients.len() &&
            r.ingredients.iter().all(|i| ingredients.contains(i))
        })
    }
}

impl Default for CraftingMechanic {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crafting_recipe() {
        let mut c = CraftingMechanic::new();
        c.register_recipe(Recipe {
            id: "wooden_sword".to_string(),
            recipe_type: RecipeType::Shaped,
            ingredients: vec![1, 2], // planks + stick
            result: 3,
            result_count: 1,
        });
        assert!(c.find_recipe(&[1, 2]).is_some());
    }
}
