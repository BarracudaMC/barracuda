//! net.minecraft.world.entity.Mob -> mob.rs
//! Mob base class: AI target selector, attributes.

use super::living_entity::LivingEntity;
use crate::math::Vec3;

/// AI goal priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AIPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Mob entity with AI.
#[derive(Debug, Clone)]
pub struct Mob {
    pub living: LivingEntity,
    pub ai_priority: AIPriority,
    pub target_entity: Option<u32>,
    pub attack_damage: f32,
    pub movement_speed: f32,
}

impl Mob {
    pub fn new(id: u32, pos: Vec3, max_health: f32) -> Self {
        Self {
            living: LivingEntity::new(id, pos, max_health),
            ai_priority: AIPriority::Normal,
            target_entity: None,
            attack_damage: 2.0,
            movement_speed: 0.25,
        }
    }

    pub fn set_target(&mut self, target: Option<u32>) {
        self.target_entity = target;
    }

    pub fn is_alive(&self) -> bool {
        self.living.is_alive()
    }

    pub fn pos(&self) -> Vec3 {
        self.living.pos()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mob_new() {
        let m = Mob::new(1, Vec3::ZERO, 20.0);
        assert_eq!(m.ai_priority, AIPriority::Normal);
        assert!(m.target_entity.is_none());
        assert!(m.is_alive());
    }

    #[test]
    fn mob_target() {
        let mut m = Mob::new(1, Vec3::ZERO, 20.0);
        m.set_target(Some(42));
        assert_eq!(m.target_entity, Some(42));
    }
}
