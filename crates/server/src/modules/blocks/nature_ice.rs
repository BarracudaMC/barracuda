//! net.minecraft.world.level.block.SnowBlock, SnowLayerBlock, IceBlock,
//! PackedIceBlock, BlueIceBlock, FrostedIceBlock -> nature_ice.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let snow = Block::new(0, "snow", Material::Snow);
    registry.register("snow");
    let _ = snow;

    let snow_block = Block::new(0, "snow_block", Material::Snow);
    registry.register("snow_block");
    let _ = snow_block;

    let ice = Block::new(0, "ice", Material::Ice);
    registry.register("ice");
    let _ = ice;

    let packed_ice = Block::new(0, "packed_ice", Material::Ice);
    registry.register("packed_ice");
    let _ = packed_ice;

    let blue_ice = Block::new(0, "blue_ice", Material::Ice);
    registry.register("blue_ice");
    let _ = blue_ice;

    let frosted_ice = Block::new(0, "frosted_ice", Material::Ice);
    registry.register("frosted_ice");
    let _ = frosted_ice;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_ice_family() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("ice").is_some());
        assert!(reg.get("blue_ice").is_some());
        assert!(reg.get("snow_block").is_some());
    }
}
