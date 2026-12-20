//! net.minecraft.world.level.block.NetherrackBlock, SoulSandBlock, SoulSoilBlock,
//! MagmaBlock, GlowstoneBlock, ShroomlightBlock, EndStoneBlock, EndStoneBrickBlock,
//! PurpurBlock, ChorusPlantBlock, ChorusFlowerBlock -> block_nether_end.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let nether_blocks = [
        ("netherrack", Material::Earth),
        ("soul_sand", Material::Earth),
        ("soul_soil", Material::Earth),
        ("magma_block", Material::Earth),
        ("glowstone", Material::Stone),
        ("shroomlight", Material::Plant),
    ];

    for (name, material) in nether_blocks {
        let block = Block::new(0, name, material);
        registry.register(name);
        let _ = block;
    }

    let end_blocks = [
        ("end_stone", Material::Earth),
        ("end_stone_bricks", Material::Stone),
        ("purpur_block", Material::Stone),
        ("chorus_plant", Material::Plant),
        ("chorus_flower", Material::Plant),
    ];

    for (name, _material) in end_blocks {
        let block = Block::new(0, name, _material);
        registry.register(name);
        let _ = block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_nether_end() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("netherrack").is_some());
        assert!(reg.get("glowstone").is_some());
        assert!(reg.get("end_stone").is_some());
        assert!(reg.get("chorus_flower").is_some());
    }
}
