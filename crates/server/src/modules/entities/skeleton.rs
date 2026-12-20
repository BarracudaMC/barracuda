//! net.minecraft.world.entity.Skeleton -> skeleton.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Skeleton {
    pub mob: Mob,
    pub is_stray: bool,
}

impl Skeleton {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            is_stray: false,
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

impl Default for Skeleton {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_new() {
        let s = Skeleton::new(1, Vec3::ZERO);
        assert!(!s.is_stray);
        assert!(s.is_alive());
    }

    #[test]
    fn skeleton_ai_goals() {
        let goals = Skeleton::ai_goals();
        assert!(goals.contains(&"ranged_attack"));
    }
}
