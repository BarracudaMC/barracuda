//! net.minecraft.world.level.block.StoneBlock -> stone_block.rs
//! Stone, granite, diorite, andesite, deepslate, tuff, calcite, dripstone, basalt, amethyst.

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let stone = Block::new(1, "stone", Material::Stone);
    registry.register("stone");

    let granite = Block::new(2, "granite", Material::Stone);
    registry.register("granite");

    let polished_granite = Block::new(3, "polished_granite", Material::Stone);
    registry.register("polished_granite");

    let diorite = Block::new(4, "diorite", Material::Stone);
    registry.register("diorite");

    let polished_diorite = Block::new(5, "polished_diorite", Material::Stone);
    registry.register("polished_diorite");

    let andesite = Block::new(6, "andesite", Material::Stone);
    registry.register("andesite");

    let polished_andesite = Block::new(7, "polished_andesite", Material::Stone);
    registry.register("polished_andesite");

    let deepslate = Block::new(8, "deepslate", Material::Stone);
    registry.register("deepslate");

    let cobbled_deepslate = Block::new(9, "cobbled_deepslate", Material::Stone);
    registry.register("cobbled_deepslate");

    let polished_deepslate = Block::new(10, "polished_deepslate", Material::Stone);
    registry.register("polished_deepslate");

    let calcite = Block::new(11, "calcite", Material::Stone);
    registry.register("calcite");

    let tuff = Block::new(12, "tuff", Material::Stone);
    registry.register("tuff");

    let dripstone_block = Block::new(13, "dripstone_block", Material::Stone);
    registry.register("dripstone_block");

    let basalt = Block::new(14, "basalt", Material::Stone);
    registry.register("basalt");

    let amethyst_block = Block::new(15, "amethyst_block", Material::Stone);
    registry.register("amethyst_block");

    let budding_amethyst = Block::new(16, "budding_amethyst", Material::Stone);
    registry.register("budding_amethyst");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_stone_family() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("stone").is_some());
        assert!(reg.get("granite").is_some());
        assert!(reg.get("deepslate").is_some());
        assert!(reg.get("amethyst_block").is_some());
    }
}
