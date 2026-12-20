//! net.minecraft.world.level.block.Blocks -> blocks.rs
//! Block registry: all vanilla blocks registered here.

use crate::module::BlockRegistry;
use crate::modules::blocks::block::Block;
use crate::math::Material;

pub fn register_all(registry: &mut BlockRegistry) {
    // Air
    let _air = Block::air();
    registry.register("air");

    // Stone family
    registry.register("stone");
    registry.register("granite");
    registry.register("polished_granite");
    registry.register("diorite");
    registry.register("polished_diorite");
    registry.register("andesite");
    registry.register("polished_andesite");
    registry.register("deepslate");
    registry.register("cobbled_deepslate");
    registry.register("polished_deepslate");
    registry.register("calcite");
    registry.register("tuff");
    registry.register("dripstone_block");
    registry.register("basalt");
    registry.register("amethyst_block");
    registry.register("budding_amethyst");

    // Ores
    registry.register("coal_ore");
    registry.register("iron_ore");
    registry.register("copper_ore");
    registry.register("gold_ore");
    registry.register("redstone_ore");
    registry.register("lapis_ore");
    registry.register("diamond_ore");
    registry.register("emerald_ore");
    registry.register("nether_quartz_ore");
    registry.register("ancient_debris");
    registry.register("deepslate_coal_ore");
    registry.register("deepslate_iron_ore");
    registry.register("deepslate_copper_ore");
    registry.register("deepslate_gold_ore");
    registry.register("deepslate_redstone_ore");
    registry.register("deepslate_lapis_ore");
    registry.register("deepslate_diamond_ore");
    registry.register("deepslate_emerald_ore");

    // Wood family (12 species)
    for wood in [
        "oak", "spruce", "birch", "jungle", "acacia", "dark_oak",
        "mangrove", "cherry", "bamboo", "crimson", "warped", "pale_oak",
    ] {
        registry.register(&format!("{}_log", wood));
        registry.register(&format!("{}_wood", wood));
        registry.register(&format!("{}_planks", wood));
        registry.register(&format!("{}_leaves", wood));
        registry.register(&format!("{}_sapling", wood));
        registry.register(&format!("stripped_{}_log", wood));
        registry.register(&format!("stripped_{}_wood", wood));
    }

    // Nature
    registry.register("dirt");
    registry.register("grass_block");
    registry.register("grass_path");
    registry.register("coarse_dirt");
    registry.register("podzol");
    registry.register("mycelium");
    registry.register("rooted_dirt");
    registry.register("mud");
    registry.register("muddy_mangrove_roots");
    registry.register("mangrove_roots");
    registry.register("hanging_roots");
    registry.register("sand");
    registry.register("red_sand");
    registry.register("gravel");
    registry.register("concrete_powder");
    registry.register("snow");
    registry.register("snow_block");
    registry.register("ice");
    registry.register("packed_ice");
    registry.register("blue_ice");
    registry.register("frosted_ice");
    registry.register("clay");
    registry.register("mud_brick");
    registry.register("packed_mud");
    registry.register("vines");
    registry.register("glow_lichen");
    registry.register("spore_blossom");
    registry.register("azalea");
    registry.register("flowering_azalea");
    registry.register("moss_block");
    registry.register("moss_carpet");

    // Fluids
    registry.register("water");
    registry.register("lava");
    registry.register("bubble_column");

    // Redstone
    registry.register("redstone_block");
    registry.register("redstone_torch");
    registry.register("redstone_repeater");
    registry.register("redstone_comparator");
    registry.register("piston");
    registry.register("sticky_piston");
    registry.register("observer");
    registry.register("redstone_lamp");
    registry.register("powered_rail");
    registry.register("detector_rail");
    registry.register("activator_rail");
    registry.register("rail");
    registry.register("note_block");
    registry.register("bell");

    // Functional
    registry.register("chest");
    registry.register("trapped_chest");
    registry.register("barrel");
    registry.register("shulker_box");
    registry.register("hopper");
    registry.register("dropper");
    registry.register("dispenser");
    registry.register("furnace");
    registry.register("blast_furnace");
    registry.register("smoker");
    registry.register("campfire");
    registry.register("soul_campfire");
    registry.register("crafting_table");
    registry.register("enchanting_table");
    registry.register("anvil");
    registry.register("grindstone");
    registry.register("brewing_stand");
    registry.register("stonecutter");
    registry.register("loom");
    registry.register("cartography_table");
    registry.register("fletching_table");
    registry.register("smithing_table");
    registry.register("beacon");
    registry.register("end_portal");
    registry.register("end_gateway");
    registry.register("respawn_anchor");

    // Mechanics
    registry.register("bed");
    registry.register("cake");
    registry.register("jukebox");
    registry.register("lectern");
    registry.register("composter");
    registry.register("beehive");
    registry.register("bee_nest");

    // Decoration
    for color in [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink",
        "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ] {
        registry.register(&format!("{}_wool", color));
        registry.register(&format!("{}_concrete", color));
        registry.register(&format!("{}_terracotta", color));
        registry.register(&format!("{}_stained_glass", color));
        registry.register(&format!("{}_candle", color));
        registry.register(&format!("{}_carpet", color));
        registry.register(&format!("{}_trapdoor", color));
        registry.register(&format!("{}_button", color));
        registry.register(&format!("{}_pressure_plate", color));
        registry.register(&format!("{}_sign", color));
        registry.register(&format!("{}_banner", color));
    }

    registry.register("glass");
    registry.register("cobweb");
    registry.register("netherrack");
    registry.register("soul_sand");
    registry.register("soul_soil");
    registry.register("magma_block");
    registry.register("glowstone");
    registry.register("shroomlight");
    registry.register("end_stone");
    registry.register("end_stone_bricks");
    registry.register("purpur_block");
    registry.register("chorus_plant");
    registry.register("chorus_flower");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_creates_blocks() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("stone").is_some());
        assert!(reg.get("oak_log").is_some());
        assert!(reg.get("water").is_some());
        assert!(reg.get("redstone_torch").is_some());
        assert!(reg.get("bedrock").is_none()); // not registered in this simplified set
    }
}
