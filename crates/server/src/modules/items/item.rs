//! net.minecraft.world.item.Item -> item.rs
//! Base item class.

use serde::{Deserialize, Serialize};

/// Item rarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

/// Base item definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: u16,
    pub name: String,
    pub max_stack: u8,
    pub durability: Option<u16>,
    pub rarity: Rarity,
    pub is_food: bool,
    pub is_weapon: bool,
    pub is_armor: bool,
    pub is_tool: bool,
}

impl Item {
    pub fn new(id: u16, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            max_stack: 64,
            durability: None,
            rarity: Rarity::Common,
            is_food: false,
            is_weapon: false,
            is_armor: false,
            is_tool: false,
        }
    }

    pub fn with_max_stack(mut self, max: u8) -> Self {
        self.max_stack = max;
        self
    }

    pub fn with_durability(mut self, dur: u16) -> Self {
        self.durability = Some(dur);
        self
    }

    pub fn as_food(mut self) -> Self {
        self.is_food = true;
        self.max_stack = 64;
        self
    }

    pub fn as_weapon(mut self) -> Self {
        self.is_weapon = true;
        self.max_stack = 1;
        self
    }

    pub fn as_armor(mut self) -> Self {
        self.is_armor = true;
        self.max_stack = 1;
        self
    }

    pub fn as_tool(mut self) -> Self {
        self.is_tool = true;
        self.max_stack = 1;
        self
    }
}

impl Default for Item {
    fn default() -> Self {
        Self::new(0, "air")
    }
}

/// Item registry entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemEntry {
    pub item: Item,
}

impl ItemEntry {
    pub fn new(item: Item) -> Self {
        Self { item }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_default_stack_64() {
        let item = Item::new(1, "stone");
        assert_eq!(item.max_stack, 64);
        assert!(!item.is_food);
    }

    #[test]
    fn item_as_food() {
        let item = Item::new(2, "bread").as_food();
        assert!(item.is_food);
        assert_eq!(item.max_stack, 64);
    }

    #[test]
    fn item_as_sword() {
        let item = Item::new(3, "iron_sword").as_weapon().with_durability(251);
        assert!(item.is_weapon);
        assert_eq!(item.durability, Some(251));
        assert_eq!(item.max_stack, 1);
    }
}
