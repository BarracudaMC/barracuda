//! net.minecraft.world.entity.Enderman -> enderman.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Enderman {
    pub mob: Mob,
    pub is_angry: bool,
    pub teleport_cooldown: i32,
}

impl Enderman {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            is_angry: false,
            teleport_cooldown: 0,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "swim",
            "look_at_player",
            "water_avoiding_random_stroll",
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

impl Default for Enderman {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enderman_new() {
        let e = Enderman::new(1, Vec3::ZERO);
        assert!(!e.is_angry);
    }
}
