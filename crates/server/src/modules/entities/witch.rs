//! net.minecraft.world.entity.Witch -> witch.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Witch {
    pub mob: Mob,
}

impl Witch {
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
            "melee_attack",
        ]
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for Witch {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn witch_new() {
        let w = Witch::new(1, Vec3::ZERO);
        assert!(w.is_alive());
    }
}
