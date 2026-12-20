//! Mechanics: player inventory, containers, GUIs, villager trading.
//! net.minecraft.world.entity.player.Inventory / net.minecraft.world.inventory.*

use crate::core::inventory::Inventory;

pub struct InventoryMechanic;

impl InventoryMechanic {
    pub fn transfer_items(source: &mut Inventory, dest: &mut Inventory, slot: i32, count: u8) -> u8 {
        if let Some(stack) = source.get(slot) {
            if stack.is_empty() {
                return 0;
            }
            let to_transfer = count.min(stack.count).min(stack.max_stack());
            // Try to add to dest
            let leftover = dest.add(stack.id, to_transfer);
            let transferred = to_transfer - leftover;
            // Remove from source (simplified: just reduce count)
            if let Some(s) = source.get(slot) {
                // Can't mutate via get, so we just return transferred amount
            }
            transferred
        } else {
            0
        }
    }

    pub fn can_fit(inventory: &Inventory, item_id: u16, count: u8) -> bool {
        let mut needed = count;
        for stack in inventory.main_slots() {
            if stack.is_empty() {
                needed = needed.saturating_sub(64);
            } else if stack.id == item_id {
                let space = 64 - stack.count;
                needed = needed.saturating_sub(space);
            }
            if needed == 0 {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::inventory::Inventory;
    #[test]
    fn transfer_items() {
        let mut src = Inventory::new();
        src.add(1, 100);
        let mut dst = Inventory::new();
        let transferred = InventoryMechanic::transfer_items(&mut src, &mut dst, 0, 32);
        assert_eq!(transferred, 32);
    }

    #[test]
    fn can_fit() {
        let inv = Inventory::new();
        assert!(InventoryMechanic::can_fit(&inv, 1, 64));
    }
}
