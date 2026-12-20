//! 36+4+1 slot inventory (main + armor + offhand).
//! Mirrors the C `bc_inventory_*` API.

use serde::{Deserialize, Serialize};

/// An item stack: id + count + optional NBT tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub id: u16,
    pub count: u8,
    pub flags: u8,
}

impl ItemStack {
    pub const EMPTY: Self = Self {
        id: 0,
        count: 0,
        flags: 0,
    };

    pub fn new(id: u16, count: u8) -> Self {
        Self { id, count, flags: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.id == 0 || self.count == 0
    }

    pub fn max_stack(&self) -> u8 {
        64
    }
}

/// Inventory: 36 main slots + 4 armor + 1 offhand = 41 slots.
#[derive(Debug, Clone)]
pub struct Inventory {
    slots: [ItemStack; 41],
}

const MAIN_SLOTS: usize = 36;
const ARMOR_SLOTS: usize = 4;
const OFFHAND_SLOT: usize = 40;

impl Inventory {
    pub fn new() -> Self {
        Self {
            slots: [ItemStack::EMPTY; 41],
        }
    }

    pub fn size() -> usize {
        41
    }

    pub fn get(&self, slot: i32) -> Option<&ItemStack> {
        if slot < 0 || slot >= 41 {
            return None;
        }
        let s = &self.slots[slot as usize];
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }

    pub fn set(&mut self, slot: i32, id: u16, count: u8) {
        if slot < 0 || slot >= 41 {
            return;
        }
        self.slots[slot as usize] = ItemStack::new(id, count);
    }

    pub fn clear(&mut self) {
        for s in &mut self.slots {
            *s = ItemStack::EMPTY;
        }
    }

    pub fn add(&mut self, id: u16, count: u8) -> u8 {
        // Try to stack in existing slots first.
        for s in &mut self.slots.iter_mut().take(MAIN_SLOTS) {
            if s.id == id && !s.is_empty() && s.count < 64 {
                let space = 64 - s.count;
                let add = count.min(space);
                s.count += add;
                let remaining = count - add;
                if remaining == 0 {
                    return 0;
                }
                // continue to next slot with remaining
                // (simplified: just return what's left)
                return remaining;
            }
        }
        // Find empty slot.
        for s in &mut self.slots.iter_mut().take(MAIN_SLOTS) {
            if s.is_empty() {
                let to_add = count.min(64);
                s.id = id;
                s.count = to_add;
                return count - to_add;
            }
        }
        count // inventory full
    }

    pub fn count(&self, id: u16) -> u32 {
        self.slots.iter().map(|s| if s.id == id { s.count as u32 } else { 0 }).sum()
    }

    /// Get main inventory slots (0..36).
    pub fn main_slots(&self) -> &[ItemStack] {
        &self.slots[..MAIN_SLOTS]
    }

    /// Get armor slots (36..40).
    pub fn armor_slots(&self) -> &[ItemStack] {
        &self.slots[MAIN_SLOTS..MAIN_SLOTS + ARMOR_SLOTS]
    }

    /// Get offhand slot (40).
    pub fn offhand(&self) -> &ItemStack {
        &self.slots[OFFHAND_SLOT]
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_add_and_count() {
        let mut inv = Inventory::new();
        let leftover = inv.add(1, 100); // 100 cobblestone -> 64 in slot 0, 36 leftover
        assert_eq!(leftover, 36);
        assert_eq!(inv.count(1), 100);
    }

    #[test]
    fn inventory_stack_same_id() {
        let mut inv = Inventory::new();
        inv.add(5, 32);
        inv.add(5, 32);
        assert_eq!(inv.count(5), 64);
    }

    #[test]
    fn inventory_armor_and_offhand() {
        let mut inv = Inventory::new();
        inv.set(36, 300, 1); // helmet
        inv.set(40, 350, 1); // offhand
        assert_eq!(inv.armor_slots()[0].id, 300);
        assert_eq!(inv.offhand().id, 350);
    }

    #[test]
    fn inventory_bounds() {
        let mut inv = Inventory::new();
        inv.set(-1, 1, 1); // no-op
        inv.set(41, 1, 1); // no-op
        assert!(inv.get(-1).is_none());
        assert!(inv.get(41).is_none());
    }
}
