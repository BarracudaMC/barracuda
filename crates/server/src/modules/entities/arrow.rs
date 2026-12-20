//! net.minecraft.world.entity.Arrow -> arrow.rs

use super::entity::Entity;
use crate::math::Vec3;

pub struct Arrow {
    pub base: Entity,
    pub owner_id: Option<u32>,
    pub damage: f32,
}

impl Arrow {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            base: Entity::new(id, pos, 0.5, 0.5),
            owner_id: None,
            damage: 2.0,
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
    fn arrow_new() {
        let a = Arrow::new(1, Vec3::ZERO);
        assert!(a.is_alive());
    }
}
