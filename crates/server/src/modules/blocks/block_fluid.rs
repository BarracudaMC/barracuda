//! net.minecraft.world.level.block.WaterBlock, LavaBlock, FlowingFluidBlock,
//! BubbleColumnBlock -> block_fluid.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let water = Block::new(0, "water", Material::Water);
    registry.register("water");
    let _ = water;

    let lava = Block::new(0, "lava", Material::Lava);
    registry.register("lava");
    let _ = lava;

    let bubble_column = Block::new(0, "bubble_column", Material::Water);
    registry.register("bubble_column");
    let _ = bubble_column;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_fluids() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("water").is_some());
        assert!(reg.get("lava").is_some());
    }
}
