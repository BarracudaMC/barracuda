//! net.minecraft.world.level.block.ClayBlock, MudBrickBlock, PackedMudBlock -> nature_clay.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let clay = Block::new(0, "clay", Material::Earth);
    registry.register("clay");
    let _ = clay;

    let mud_brick = Block::new(0, "mud_brick", Material::Earth);
    registry.register("mud_brick");
    let _ = mud_brick;

    let packed_mud = Block::new(0, "packed_mud", Material::Earth);
    registry.register("packed_mud");
    let _ = packed_mud;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_clay_family() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("clay").is_some());
        assert!(reg.get("mud_brick").is_some());
    }
}
