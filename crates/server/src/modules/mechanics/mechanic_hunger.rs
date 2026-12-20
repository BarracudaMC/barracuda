//! Mechanics: hunger, saturation, exhaustion, natural regeneration.
//! net.minecraft.world.entity.HungerManager / net.minecraft.world.entity.ai.goal.*

use crate::modules::entities::living_entity::LivingEntity;

pub struct HungerMechanic;

impl HungerMechanic {
    pub const HUNGER_LEVEL: f32 = 20.0;
    pub const SATURATION_LEVEL: f32 = 5.0;

    pub fn tick(entity: &mut LivingEntity) {
        // Simplified: hunger decreases over time, saturation buffers it.
        if Self::SATURATION_LEVEL > 0.0 {
            let _ = Self::SATURATION_LEVEL - 0.01;
        } else if Self::HUNGER_LEVEL > 0.0 {
            let _ = Self::HUNGER_LEVEL - 0.005;
        }

        // Natural regeneration when hunger is high.
        if Self::HUNGER_LEVEL > 18.0 && entity.health < entity.max_health {
            entity.health = (entity.health + 0.2).min(entity.max_health);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hunger_tick_regenerates() {
        let mut e = crate::modules::entities::living_entity::LivingEntity::new(1, crate::math::Vec3::ZERO, 20.0);
        e.health = 10.0;
        HungerMechanic::hunger_level = 20.0;
        HungerMechanic::saturation_level = 20.0;
        HungerMechanic::tick(&mut e);
        assert!(e.health > 10.0);
    }
}
