//! net.minecraft.world.item.ItemStack -> item_stack.rs

use serde::{Deserialize, Serialize};

/// An item stack: id + count + optional NBT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: u16,
    pub count: u8,
    pub nbt: Option<String>,
}

impl ItemStack {
    pub const EMPTY: Self = Self {
        id: 0,
        count: 0,
        nbt: None,
    };

    pub fn new(id: u16, count: u8) -> Self {
        Self { id, count, nbt: None }
    }

    pub fn with_nbt(mut self, nbt: String) -> Self {
        self.nbt = Some(nbt);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.id == 0 || self.count == 0
    }

    pub fn max_stack(&self) -> u8 {
        64
    }

    pub fn can_stack_with(&self, other: &ItemStack) -> bool {
        self.id == other.id && self.nbt == other.nbt && !self.is_empty()
    }
}

impl Default for ItemStack {
    fn default() -> Self {
        Self::EMPTY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_stack_can_stack() {
        let a = ItemStack::new(1, 10);
        let b = ItemStack::new(1, 20);
        assert!(a.can_stack_with(&b));
    }

    #[test]
    fn item_stack_different_nbt_cannot_stack() {
        let a = ItemStack::new(1, 10).with_nbt("custom".to_string());
        let b = ItemStack::new(1, 10);
        assert!(!a.can_stack_with(&b));
    }

    #[test]
    fn item_stack_empty() {
        assert!(ItemStack::EMPTY.is_empty());
    }
}
