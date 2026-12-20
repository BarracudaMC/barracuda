//! net.minecraft.world.entity.Boat -> boat.rs

use super::entity::Entity;
use crate::math::Vec3;

pub struct Boat {
    pub base: Entity,
    pub wood_type: String,
    pub has_chest: bool,
}

impl Boat {
    pub fn new(id: u32, pos: Vec3, wood_type: &str) -> Self {
        Self {
            base: Entity::new(id, pos, 0.7, 0.7),
            wood_type: wood_type.to_string(),
            has_chest: false,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.base.is_alive
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boat_new() {
        let b = Boat::new(1, Vec3::ZERO, "oak");
        assert_eq!(b.wood_type, "oak");
    }
}
