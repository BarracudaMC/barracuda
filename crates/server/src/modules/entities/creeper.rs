//! net.minecraft.world.entity.Creeper -> creeper.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Creeper {
    pub mob: Mob,
    pub fuse_ticks: i32,
    pub is_ignited: bool,
    pub power: i32,
}

impl Creeper {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            fuse_ticks: 30,
            is_ignited: false,
            power: 3,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "swim",
            "look_at_player",
            "flee_cat",
            "creeper_swell",
            "melee_attack",
        ]
    }

    pub fn ignite(&mut self) {
        self.is_ignited = true;
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for Creeper {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creeper_new() {
        let c = Creeper::new(1, Vec3::ZERO);
        assert!(!c.is_ignited);
        assert_eq!(c.fuse_ticks, 30);
    }

    #[test]
    fn creeper_ignite() {
        let mut c = Creeper::new(1, Vec3::ZERO);
        c.ignite();
        assert!(c.is_ignited);
    }

    #[test]
    fn creeper_ai_goals() {
        let goals = Creeper::ai_goals();
        assert!(goals.contains(&"creeper_swell"));
        assert!(goals.contains(&"flee_cat"));
    }
}
