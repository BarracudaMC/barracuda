//! net.minecraft.world.entity.Phantom -> phantom.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Phantom {
    pub mob: Mob,
}

impl Phantom {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "phantom_circle",
            "phantom_dive",
        ]
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for Phantom {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phantom_new() {
        let p = Phantom::new(1, Vec3::ZERO);
        assert!(p.is_alive());
    }
}
