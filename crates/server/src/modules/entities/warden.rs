//! net.minecraft.world.entity.Warden -> warden.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Warden {
    pub mob: Mob,
    pub anger_level: i32,
    pub is_emerged: bool,
}

impl Warden {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            anger_level: 0,
            is_emerged: false,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "swim",
            "look_at_player",
            "warden_dig",
            "warden_sonic_boom",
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

impl Default for Warden {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warden_new() {
        let w = Warden::new(1, Vec3::ZERO);
        assert_eq!(w.anger_level, 0);
    }
}
