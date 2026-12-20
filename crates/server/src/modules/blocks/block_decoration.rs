//! net.minecraft.world.level.block.WoolBlock, ConcreteBlock, TerracottaBlock,
//! GlazedTerracottaBlock, GlassBlock, StainedGlassBlock, CandleBlock,
//! CandleCakeBlock, CarpetBlock, TrapdoorBlock, DoorBlock, FenceBlock,
//! FenceGateBlock, WallBlock, StairsBlock, SlabBlock, ButtonBlock,
//! PressurePlateBlock, SignBlock, HangingSignBlock, BannerBlock,
//! ItemFrameBlock, GlowItemFrameBlock, PaintingBlock, CobwebBlock -> block_decoration.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let colors = [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink",
        "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ];

    for color in colors {
        let wool = Block::new(0, &format!("{}_wool", color), Material::Wool);
        registry.register(&format!("{}_wool", color));
        let _ = wool;

        let concrete = Block::new(0, &format!("{}_concrete", color), Material::Earth);
        registry.register(&format!("{}_concrete", color));
        let _ = concrete;

        let terracotta = Block::new(0, &format!("{}_terracotta", color), Material::Earth);
        registry.register(&format!("{}_terracotta", color));
        let _ = terracotta;

        let stained_glass = Block::new(0, &format!("{}_stained_glass", color), Material::Glass);
        registry.register(&format!("{}_stained_glass", color));
        let _ = stained_glass;

        let candle = Block::new(0, &format!("{}_candle", color), Material::Plant);
        registry.register(&format!("{}_candle", color));
        let _ = candle;

        let carpet = Block::new(0, &format!("{}_carpet", color), Material::Plant);
        registry.register(&format!("{}_carpet", color));
        let _ = carpet;

        let trapdoor = Block::new(0, &format!("{}_trapdoor", color), Material::Wood);
        registry.register(&format!("{}_trapdoor", color));
        let _ = trapdoor;

        let button = Block::new(0, &format!("{}_button", color), Material::Stone);
        registry.register(&format!("{}_button", color));
        let _ = button;

        let pressure_plate = Block::new(0, &format!("{}_pressure_plate", color), Material::Stone);
        registry.register(&format!("{}_pressure_plate", color));
        let _ = pressure_plate;

        let sign = Block::new(0, &format!("{}_sign", color), Material::Wood);
        registry.register(&format!("{}_sign", color));
        let _ = sign;

        let banner = Block::new(0, &format!("{}_banner", color), Material::Wool);
        registry.register(&format!("{}_banner", color));
        let _ = banner;
    }

    // Single blocks
    let single_blocks = [
        ("glass", Material::Glass),
        ("glazed_terracotta", Material::Earth),
        ("cobweb", Material::Web),
        ("item_frame", Material::Wood),
        ("painting", Material::Wood),
    ];

    for (name, material) in single_blocks {
        let block = Block::new(0, name, material);
        registry.register(name);
        let _ = block;
    }

    // Doors (6 materials)
    for door in ["oak", "spruce", "birch", "jungle", "acacia", "dark_oak"] {
        let block = Block::new(0, door, Material::Wood);
        registry.register(door);
        let _ = block;
    }

    // Fences and gates (12 wood types)
    for wood in [
        "oak", "spruce", "birch", "jungle", "acacia", "dark_oak",
        "mangrove", "cherry", "bamboo", "crimson", "warped", "pale_oak",
    ] {
        registry.register(&format!("{}_fence", wood));
        registry.register(&format!("{}_fence_gate", wood));
        registry.register(&format!("{}_wall", wood));
        registry.register(&format!("{}_stairs", wood));
        registry.register(&format!("{}_slab", wood));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_decoration() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("white_wool").is_some());
        assert!(reg.get("black_concrete").is_some());
        assert!(reg.get("glass").is_some());
        assert!(reg.get("oak_fence").is_some());
        assert!(reg.get("oak_stairs").is_some());
    }
}
