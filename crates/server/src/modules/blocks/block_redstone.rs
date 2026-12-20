//! net.minecraft.world.level.block.RedstoneBlock, RedstoneDustBlock,
//! RedstoneTorchBlock, RedstoneRepeaterBlock, RedstoneComparatorBlock,
//! PistonBlock, StickyPistonBlock, PistonHeadBlock, MovingPistonBlock,
//! ObserverBlock, RedstoneLampBlock, PoweredRailBlock, DetectorRailBlock,
//! ActivatorRailBlock, RailBlock, NoteBlock, BellBlock -> block_redstone.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let redstone_blocks = [
        ("redstone_block", Material::Earth),
        ("redstone_torch", Material::Plant),
        ("redstone_repeater", Material::Earth),
        ("redstone_comparator", Material::Earth),
        ("piston", Material::Wood),
        ("sticky_piston", Material::Wood),
        ("observer", Material::Stone),
        ("redstone_lamp", Material::Stone),
        ("powered_rail", Material::Metal),
        ("detector_rail", Material::Metal),
        ("activator_rail", Material::Metal),
        ("rail", Material::Metal),
        ("note_block", Material::Wood),
        ("bell", Material::Metal),
    ];

    for (name, _material) in redstone_blocks {
        let block = Block::new(0, name, _material);
        registry.register(name);
        let _ = block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_redstone() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("redstone_torch").is_some());
        assert!(reg.get("piston").is_some());
        assert!(reg.get("observer").is_some());
        assert!(reg.get("note_block").is_some());
    }
}
