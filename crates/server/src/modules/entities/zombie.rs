//! net.minecraft.world.entity.Zombie -> zombie.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Zombie {
    pub mob: Mob,
    pub is_baby: bool,
    pub is_drowned: bool,
}

impl Zombie {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            is_baby: false,
            is_drowned: false,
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

impl Default for Zombie {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zombie_new() {
        let z = Zombie::new(1, Vec3::ZERO);
        assert!(!z.is_baby);
        assert!(!z.is_drowned);
        assert!(z.is_alive());
    }

    #[test]
    fn zombie_ai_goals() {
        let goals = Zombie::ai_goals();
        assert!(goals.contains(&"melee_attack"));
        assert!(goals.contains(&"swim"));
    }
}
