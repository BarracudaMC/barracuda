//! net.minecraft.world.level.block.OreBlock -> ore_block.rs
//! All ore blocks: coal, iron, copper, gold, redstone, lapis, diamond, emerald,
//! nether quartz, ancient debris + deepslate variants.

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let ores: &[(&str, u16, Material)] = &[
        ("coal_ore", 17, Material::Stone),
        ("iron_ore", 18, Material::Stone),
        ("copper_ore", 19, Material::Stone),
        ("gold_ore", 20, Material::Stone),
        ("redstone_ore", 21, Material::Stone),
        ("lapis_ore", 22, Material::Stone),
        ("diamond_ore", 23, Material::Stone),
        ("emerald_ore", 24, Material::Stone),
        ("nether_quartz_ore", 25, Material::Stone),
        ("ancient_debris", 26, Material::Stone),
        ("deepslate_coal_ore", 27, Material::Stone),
        ("deepslate_iron_ore", 28, Material::Stone),
        ("deepslate_copper_ore", 29, Material::Stone),
        ("deepslate_gold_ore", 30, Material::Stone),
        ("deepslate_redstone_ore", 31, Material::Stone),
        ("deepslate_lapis_ore", 32, Material::Stone),
        ("deepslate_diamond_ore", 33, Material::Stone),
        ("deepslate_emerald_ore", 34, Material::Stone),
    ];

    for (name, id, material) in ores {
        let block = Block::new(*id, name, *material);
        registry.register(name);
        let _ = block; // block registered via registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_all_ores() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("coal_ore").is_some());
        assert!(reg.get("ancient_debris").is_some());
        assert!(reg.get("deepslate_diamond_ore").is_some());
    }
    }
}
