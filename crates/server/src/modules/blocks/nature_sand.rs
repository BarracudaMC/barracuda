//! net.minecraft.world.level.block.SandBlock, RedSandBlock, GravelBlock,
//! ConcretePowderBlock -> nature_sand.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let sand = Block::new(0, "sand", Material::Sand);
    registry.register("sand");
    let _ = sand;

    let red_sand = Block::new(0, "red_sand", Material::Sand);
    registry.register("red_sand");
    let _ = red_sand;

    let gravel = Block::new(0, "gravel", Material::Earth);
    registry.register("gravel");
    let _ = gravel;

    let concrete_powder = Block::new(0, "concrete_powder", Material::Earth);
    registry.register("concrete_powder");
    let _ = concrete_powder;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_sand_family() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("sand").is_some());
        assert!(reg.get("gravel").is_some());
        assert!(reg.get("concrete_powder").is_some());
    }
}
