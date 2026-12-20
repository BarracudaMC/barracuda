//! net.minecraft.world.entity.Minecart -> minecart.rs

use super::entity::Entity;
use crate::math::Vec3;

pub struct Minecart {
    pub base: Entity,
    pub cart_type: String,
}

impl Minecart {
    pub fn new(id: u32, pos: Vec3, cart_type: &str) -> Self {
        Self {
            base: Entity::new(id, pos, 0.98, 0.7),
            cart_type: cart_type.to_string(),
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
    fn minecart_new() {
        let m = Minecart::new(1, Vec3::ZERO, "chest");
        assert_eq!(m.cart_type, "chest");
    }
}
