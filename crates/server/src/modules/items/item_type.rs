//! net.minecraft.world.item.ItemType -> item_type.rs

use serde::{Deserialize, Serialize};

/// Item type registered in the game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemType {
    pub id: u16,
    pub name: String,
    pub max_stack: u8,
    pub durability: Option<u16>,
}

impl ItemType {
    pub fn new(name: &str, max_stack: u8, durability: Option<u16>) -> Self {
        Self {
            id: 0,
            name: name.to_string(),
            max_stack,
            durability,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_type_new() {
        let it = ItemType::new("iron_sword", 1, Some(251));
        assert_eq!(it.max_stack, 1);
        assert_eq!(it.durability, Some(251));
    }
}
