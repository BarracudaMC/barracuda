//! net.minecraft.world.entity.Shulker -> shulker.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Shulker {
    pub mob: Mob,
    pub is_in_shell: bool,
}

impl Shulker {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            is_in_shell: true,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "swim",
            "look_at_player",
            "shulker_hide",
            "shulker_teleport",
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

impl Default for Shulker {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shulker_new() {
        let s = Shulker::new(1, Vec3::ZERO);
        assert!(s.is_in_shell);
    }
}
