//! net.minecraft.world.level.block.Block -> block.rs
//! Base block class with properties, collision shape, and material.

use crate::math::BlockPos;

/// Material of a block (affects physics, sounds, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Air,
    Stone,
    Earth,
    Wood,
    Metal,
    Grass,
    Dirt,
    Water,
    Lava,
    Leaves,
    Glass,
    Wool,
    Sand,
    Snow,
    Ice,
    Fire,
    Explosive,
    Plant,
    Coral,
    DragonEgg,
    SoulSand,
    Web,
}

/// Block type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockType {
    Normal,
    Solid,
    Liquid,
    Transparent,
    NonFullBlock,
    Stairs,
    Fence,
    Wall,
    Gate,
    Door,
    Trapdoor,
}

/// Base block definition.
#[derive(Debug, Clone)]
pub struct Block {
    pub id: u16,
    pub name: String,
    pub material: Material,
    pub block_type: BlockType,
    pub hardness: f32,
    pub blast_resistance: f32,
    pub light_emission: u8,
    pub is_solid: bool,
    pub is_liquid: bool,
    pub is_transparent: bool,
    pub friction: f32,
}

impl Block {
    pub fn new(id: u16, name: &str, material: Material) -> Self {
        Self {
            id,
            name: name.to_string(),
            material,
            block_type: BlockType::Normal,
            hardness: match material {
                Material::Air => 0.0,
                Material::Stone => 1.5,
                Material::Wood => 2.0,
                Material::Metal => 5.0,
                Material::Explosive => 0.0,
                _ => 1.0,
            },
            blast_resistance: match material {
                Material::Stone => 6.0,
                Material::Metal => 10.0,
                Material::Explosive => 0.0,
                _ => 3.0,
            },
            light_emission: 0,
            is_solid: matches!(material, Material::Stone | Material::Wood | Material::Metal | Material::Earth | Material::Dirt | Material::Sand | Material::Snow | Material::Ice),
            is_liquid: matches!(material, Material::Water | Material::Lava),
            is_transparent: matches!(material, Material::Glass | Material::Leaves | Material::Air),
            friction: match material {
                Material::Ice => 0.98,
                Material::SoulSand => 0.6,
                _ => 0.6,
            },
        }
    }

    pub fn air() -> Self {
        Self {
            id: 0,
            name: "air".to_string(),
            material: Material::Air,
            block_type: BlockType::Normal,
            hardness: 0.0,
            blast_resistance: 0.0,
            light_emission: 0,
            is_solid: false,
            is_liquid: false,
            is_transparent: true,
            friction: 0.6,
        }
    }

    /// Get the collision shape (AABB) for this block at a position.
    pub fn collision_shape(&self, _pos: BlockPos) -> Option<crate::math::AABB> {
        if self.is_solid {
            Some(crate::math::AABB::new(
                crate::math::Vec3::new(0.0, 0.0, 0.0),
                crate::math::Vec3::new(1.0, 1.0, 1.0),
            ))
        } else {
            None
        }
    }

    /// Can this block provide a redstone signal?
    pub fn can_provide_power(&self) -> bool {
        matches!(self.block_type, BlockType::Normal) && self.material == Material::Earth
    }

    /// Is this block a full cube?
    pub fn is_full_block(&self) -> bool {
        self.is_solid && !self.is_transparent
    }
}

impl Default for Block {
    fn default() -> Self {
        Self::air()
    }
}

/// Block state properties (facing, half, waterlogged, age, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockState {
    pub block_id: u16,
    pub properties: std::collections::HashMap<String, String>,
}

impl BlockState {
    pub fn new(block_id: u16) -> Self {
        Self {
            block_id,
            properties: std::collections::HashMap::new(),
        }
    }

    pub fn with_property(mut self, key: &str, value: &str) -> Self {
        self.properties.insert(key.to_string(), value.to_string());
        self
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }
}

impl Default for BlockState {
    fn default() -> Self {
        Self::new(0)
    }
}

/// Block registry entry.
#[derive(Debug, Clone)]
pub struct BlockEntry {
    pub block: Block,
    pub default_state: BlockState,
}

impl BlockEntry {
    pub fn new(block: Block) -> Self {
        Self {
            default_state: BlockState::new(block.id),
            block,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_air_is_transparent_and_not_solid() {
        let b = Block::air();
        assert!(!b.is_solid);
        assert!(b.is_transparent);
        assert_eq!(b.material, Material::Air);
    }

    #[test]
    fn block_stone_is_solid() {
        let b = Block::new(1, "stone", Material::Stone);
        assert!(b.is_solid);
        assert!(!b.is_transparent);
        assert_eq!(b.hardness, 1.5);
    }

    #[test]
    fn block_state_properties() {
        let mut s = BlockState::new(1);
        s = s.with_property("facing", "north");
        assert_eq!(s.get("facing"), Some("north"));
        assert_eq!(s.get("nonexistent"), None);
    }

    #[test]
    fn collision_shape_air_is_none() {
        let b = Block::air();
        assert!(b.collision_shape(BlockPos::new(0, 0, 0)).is_none());
    }
}
