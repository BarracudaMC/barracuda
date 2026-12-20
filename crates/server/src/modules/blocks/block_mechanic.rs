//! net.minecraft.world.level.block.BedBlock, CakeBlock, JukeboxBlock, LecternBlock,
//! ComposterBlock, BeehiveBlock, BeeNestBlock -> block_mechanic.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let mechanic_blocks = [
        ("bed", Material::Plant),
        ("cake", Material::Earth),
        ("jukebox", Material::Wood),
        ("lectern", Material::Wood),
        ("composter", Material::Wood),
        ("beehive", Material::Wood),
        ("bee_nest", Material::Wood),
    ];

    for (name, material) in mechanic_blocks {
        let block = Block::new(0, name, material);
        registry.register(name);
        let _ = block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_mechanic() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("bed").is_some());
        assert!(reg.get("cake").is_some());
        assert!(reg.get("beehive").is_some());
    }
}
