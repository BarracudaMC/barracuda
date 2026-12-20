//! net.minecraft.world.level.block.VinesBlock, GlowLichenBlock, SporeBlossomBlock,
//! AzaleaBlock, FloweringAzaleaBlock, MossBlock, MossCarpetBlock -> nature_plants.rs

use crate::module::BlockRegistry;
use crate::math::{Block, Material};

pub fn register_all(registry: &mut BlockRegistry) {
    let vines = Block::new(0, "vines", Material::Plant);
    registry.register("vines");
    let _ = vines;

    let glow_lichen = Block::new(0, "glow_lichen", Material::Plant);
    registry.register("glow_lichen");
    let _ = glow_lichen;

    let spore_blossom = Block::new(0, "spore_blossom", Material::Plant);
    registry.register("spore_blossom");
    let _ = spore_blossom;

    let azalea = Block::new(0, "azalea", Material::Plant);
    registry.register("azalea");
    let _ = azalea;

    let flowering_azalea = Block::new(0, "flowering_azalea", Material::Plant);
    registry.register("flowering_azalea");
    let _ = flowering_azalea;

    let moss = Block::new(0, "moss_block", Material::Plant);
    registry.register("moss_block");
    let _ = moss;

    let moss_carpet = Block::new(0, "moss_carpet", Material::Plant);
    registry.register("moss_carpet");
    let _ = moss_carpet;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_plant_blocks() {
        let mut reg = BlockRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("vines").is_some());
        assert!(reg.get("moss_block").is_some());
        assert!(reg.get("azalea").is_some());
    }
}
