//! net.minecraft.world.level.block.DirtBlock, GrassBlock, CoarseDirtBlock,
//! PodzolBlock, MyceliumBlock, MudBlock, RootedDirtBlock, MuddyMangroveRootsBlock,
//! HangingRootsBlock -> nature_dirt.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let dirt = Block::new(0, "dirt", Material::Dirt);
    registry.register("dirt");
    let _ = dirt;

    let grass = Block::new(0, "grass_block", Material::Grass);
    registry.register("grass_block");
    let _ = grass;

    let grass_path = Block::new(0, "grass_path", Material::Earth);
    registry.register("grass_path");
    let _ = grass_path;

    let coarse_dirt = Block::new(0, "coarse_dirt", Material::Dirt);
    registry.register("coarse_dirt");
    let _ = coarse_dirt;

    let podzol = Block::new(0, "podzol", Material::Earth);
    registry.register("podzol");
    let _ = podzol;

    let mycelium = Block::new(0, "mycelium", Material::Earth);
    registry.register("mycelium");
    let _ = mycelium;

    let rooted_dirt = Block::new(0, "rooted_dirt", Material::Dirt);
    registry.register("rooted_dirt");
    let _ = rooted_dirt;

    let mud = Block::new(0, "mud", Material::Dirt);
    registry.register("mud");
    let _ = mud;

    let mangrove_roots = Block::new(0, "mangrove_roots", Material::Plant);
    registry.register("mangrove_roots");
    let _ = mangrove_roots;

    let muddy_roots = Block::new(0, "muddy_mangrove_roots", Material::Plant);
    registry.register("muddy_mangrove_roots");
    let _ = muddy_roots;

    let hanging_roots = Block::new(0, "hanging_roots", Material::Plant);
    registry.register("hanging_roots");
    let _ = hanging_roots;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_dirt_family() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("dirt").is_some());
        assert!(reg.get("grass_block").is_some());
        assert!(reg.get("mud").is_some());
        assert!(reg.get("mycelium").is_some());
    }
}
