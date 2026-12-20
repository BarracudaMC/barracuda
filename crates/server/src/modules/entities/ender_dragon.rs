//! net.minecraft.world.entity.EnderDragon -> ender_dragon.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct EnderDragon {
    pub mob: Mob,
    pub phase: i32,
}

impl EnderDragon {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 200.0),
            phase: 0,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "dragon_breath",
            "dragon_fireball",
        ]
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for EnderDragon {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ender_dragon_new() {
        let d = EnderDragon::new(1, Vec3::ZERO);
        assert_eq!(d.mob.living.max_health, 200.0);
    }
}
