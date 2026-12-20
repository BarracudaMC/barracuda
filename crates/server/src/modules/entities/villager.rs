//! net.minecraft.world.entity.Villager -> villager.rs

use super::mob::Mob;
use crate::math::Vec3;

pub struct Villager {
    pub mob: Mob,
    pub profession: String,
    pub level: u8,
}

impl Villager {
    pub fn new(id: u32, pos: Vec3) -> Self {
        Self {
            mob: Mob::new(id, pos, 20.0),
            profession: "nitwit".to_string(),
            level: 1,
        }
    }

    pub fn ai_goals() -> Vec<&'static str> {
        vec![
            "villager_work",
            "villager_gossip",
            "villager_interact",
            "villager_retaliate",
        ]
    }

    pub fn is_alive(&self) -> bool {
        self.mob.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.mob.pos()
    }
}

impl Default for Villager {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn villager_new() {
        let v = Villager::new(1, Vec3::ZERO);
        assert_eq!(v.profession, "nitwit");
    }
}
