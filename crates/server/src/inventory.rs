/*
 * Barracuda Engine - Inventory (Rust binding)
 * Safe wrapper over the C `bc_inventory` (36 main + 4 armor + 1 offhand).
 * Used by the Lua `player:inventory()` proxy.
 */

#![allow(missing_docs)]
#![allow(unsafe_code)]

use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Item {
    pub id: u16,
    pub count: u8,
    pub flags: u8,
}

#[repr(C)]
struct BcInventory {
    _private: [u8; 0],
}

extern "C" {
    fn bc_inventory_create() -> *mut BcInventory;
    fn bc_inventory_destroy(inv: *mut BcInventory);
    fn bc_inventory_get(inv: *const BcInventory, slot: i32, out: *mut Item) -> i32;
    fn bc_inventory_set(inv: *mut BcInventory, slot: i32, id: u16, count: u8);
    fn bc_inventory_clear(inv: *mut BcInventory);
    fn bc_inventory_add(inv: *mut BcInventory, id: u16, count: u8) -> i32;
    fn bc_inventory_count(inv: *const BcInventory, id: u16) -> i32;
    fn bc_inventory_size() -> i32;
}

/// A player inventory.
pub struct Inventory {
    raw: *mut BcInventory,
    _marker: std::marker::PhantomData<*mut c_void>,
}

impl Inventory {
    /// Create an empty inventory.
    pub fn new() -> Self {
        Self {
            raw: unsafe { bc_inventory_create() },
            _marker: std::marker::PhantomData,
        }
    }

    /// Get the item in `slot` (None if empty).
    pub fn get(&self, slot: i32) -> Option<Item> {
        let mut out = Item::default();
        let r = unsafe { bc_inventory_get(self.raw, slot, &mut out) };
        if r == 1 {
            Some(out)
        } else {
            None
        }
    }

    /// Set a slot.
    pub fn set(&mut self, slot: i32, id: u16, count: u8) {
        unsafe { bc_inventory_set(self.raw, slot, id, count) };
    }

    /// Clear all slots.
    pub fn clear(&mut self) {
        unsafe { bc_inventory_clear(self.raw) };
    }

    /// Add items; returns leftover count.
    pub fn add(&mut self, id: u16, count: u8) -> u8 {
        let leftover = unsafe { bc_inventory_add(self.raw, id, count) };
        leftover.clamp(0, 255) as u8
    }

    /// Count of a given item id.
    pub fn count(&self, id: u16) -> i32 {
        unsafe { bc_inventory_count(self.raw, id) }
    }

    /// Total slots.
    pub fn size() -> i32 {
        unsafe { bc_inventory_size() }
    }
}

impl Drop for Inventory {
    fn drop(&mut self) {
        unsafe { bc_inventory_destroy(self.raw) };
    }
}

// The C inventory is only ever accessed under the SharedCtx mutex, so moving
// the handle across threads is safe.
unsafe impl Send for Inventory {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_count() {
        let mut inv = Inventory::new();
        inv.set(0, 1, 5);
        assert_eq!(inv.count(1), 5);
        let leftover = inv.add(1, 3);
        assert_eq!(leftover, 0);
        assert_eq!(inv.count(1), 8);
        assert!(inv.get(0).is_some());
        assert!(inv.get(35).is_none());
    }
}
