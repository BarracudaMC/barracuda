//! net.minecraft.world.level.block.ChestBlock, TrappedChestBlock, BarrelBlock,
//! ShulkerBoxBlock (+colors), HopperBlock, DropperBlock, DispenserBlock,
//! FurnaceBlock, BlastFurnaceBlock, SmokerBlock, CampfireBlock, SoulCampfireBlock,
//! CraftingTableBlock, EnchantingTableBlock, AnvilBlock, GrindstoneBlock,
//! BrewingStandBlock, StonecutterBlock, LoomBlock, CartographyTableBlock,
//! FletchingTableBlock, SmithingTableBlock, BeaconBlock, EndPortalBlock,
//! EndGatewayBlock, RespawnAnchorBlock -> block_functional.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let functional_blocks = [
        ("chest", Material::Wood),
        ("trapped_chest", Material::Wood),
        ("barrel", Material::Wood),
        ("hopper", Material::Metal),
        ("dropper", Material::Stone),
        ("dispenser", Material::Stone),
        ("furnace", Material::Stone),
        ("blast_furnace", Material::Stone),
        ("smoker", Material::Stone),
        ("campfire", Material::Earth),
        ("soul_campfire", Material::Earth),
        ("crafting_table", Material::Wood),
        ("enchanting_table", Material::Stone),
        ("anvil", Material::Metal),
        ("grindstone", Material::Stone),
        ("brewing_stand", Material::Stone),
        ("stonecutter", Material::Stone),
        ("loom", Material::Wood),
        ("cartography_table", Material::Wood),
        ("fletching_table", Material::Wood),
        ("smithing_table", Material::Wood),
        ("beacon", Material::Glass),
        ("end_portal", Material::Stone),
        ("end_gateway", Material::Stone),
        ("respawn_anchor", Material::Stone),
    ];

    for (name, material) in functional_blocks {
        let block = Block::new(0, name, material);
        registry.register(name);
        let _ = block;
    }

    // Shulker boxes (16 colors)
    for color in [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink",
        "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ] {
        let name = format!("{}_shulker_box", color);
        let block = Block::new(0, &name, Material::Wood);
        registry.register(&name);
        let _ = block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_functional() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("chest").is_some());
        assert!(reg.get("furnace").is_some());
        assert!(reg.get("enchanting_table").is_some());
        assert!(reg.get("beacon").is_some());
        assert!(reg.get("white_shulker_box").is_some());
        assert!(reg.get("black_shulker_box").is_some());
    }
}
