//! net.minecraft.world.level.block.LogBlock, WoodTypes, LeavesBlock, PlanksBlock,
//! SaplingBlock, StrippedWoodBlock, StrippedLogBlock -> wood_block.rs
//! All 12 wood species.

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let woods = [
        "oak", "spruce", "birch", "jungle", "acacia", "dark_oak",
        "mangrove", "cherry", "bamboo", "crimson", "warped", "pale_oak",
    ];

    for wood in woods {
        // Log
        let log = Block::new(0, &format!("{}_log", wood), Material::Wood);
        registry.register(&format!("{}_log", wood));
        let _ = log;

        // Wood (stripped log variant)
        let wood_block = Block::new(0, &format!("{}_wood", wood), Material::Wood);
        registry.register(&format!("{}_wood", wood));
        let _ = wood_block;

        // Planks
        let planks = Block::new(0, &format!("{}_planks", wood), Material::Wood);
        registry.register(&format!("{}_planks", wood));
        let _ = planks;

        // Leaves
        let leaves = Block::new(0, &format!("{}_leaves", wood), Material::Leaves);
        registry.register(&format!("{}_leaves", wood));
        let _ = leaves;

        // Sapling
        let sapling = Block::new(0, &format!("{}_sapling", wood), Material::Plant);
        registry.register(&format!("{}_sapling", wood));
        let _ = sapling;

        // Stripped log
        let stripped_log = Block::new(0, &format!("stripped_{}_log", wood), Material::Wood);
        registry.register(&format!("stripped_{}_log", wood));
        let _ = stripped_log;

        // Stripped wood
        let stripped_wood = Block::new(0, &format!("stripped_{}_wood", wood), Material::Wood);
        registry.register(&format!("stripped_{}_wood", wood));
        let _ = stripped_wood;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_all_woods() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        for wood in ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak",
                     "mangrove", "cherry", "bamboo", "crimson", "warped", "pale_oak"] {
            assert!(reg.get(&format!("{}_log", wood)).is_some(), "missing {}_log", wood);
            assert!(reg.get(&format!("{}_planks", wood)).is_some(), "missing {}_planks", wood);
            assert!(reg.get(&format!("{}_leaves", wood)).is_some(), "missing {}_leaves", wood);
        }
    }
}
