//! net.minecraft.world.entity.Ghast -> ghast.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Ghast {
    pub mob: Mob,
}

impl Ghast {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "swim",
            "look_at_player",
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

impl Default for Ghast {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ghast_new() {
        let g = Ghast::new(1, Vec3::ZERO);
        assert!(g.is_alive());
    }
}
