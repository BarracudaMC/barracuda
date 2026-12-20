//! net.minecraft.world.entity.Blaze -> blaze.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Blaze {
    pub mob: Mob,
}

impl Blaze {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "swim",
            "look_at_player",
            "water_avoiding_random_stroll",
            "ranged_attack",
        ]
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for Blaze {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blaze_new() {
        let b = Blaze::new(1, Vec3::ZERO);
        assert!(b.is_alive());
    }
}
