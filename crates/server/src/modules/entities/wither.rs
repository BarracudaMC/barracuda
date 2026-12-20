//! net.minecraft.world.entity.Wither -> wither.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Wither {
    pub mob: Mob,
    pub shield_active: bool,
}

impl Wither {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 300.0),
            shield_active: true,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "wither_skull",
        ]
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for Wither {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wither_new() {
        let w = Wither::new(1, Vec3::ZERO);
        assert!(w.shield_active);
    }
}
