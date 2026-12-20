//! net.minecraft.world.entity.LivingEntity -> living_entity.rs
//! Living entity: health, armor, potion effects.

use super::entity::Entity;

/// Living entity with health and attributes.
#[derive(Debug, Clone)]
pub struct LivingEntity {
    pub base: Entity,
    pub health: f32,
    pub max_health: f32,
    pub armor: f32,
    pub armor_toughness: f32,
    pub knockback_resistance: f32,
}

impl LivingEntity {
    pub fn new(id: u32, pos: crate::math::Vec3, max_health: f32) -> Self {
        Self {
            base: Entity::new(id, pos, 0.6, 1.8),
            health: max_health,
            max_health,
            armor: 0.0,
            armor_toughness: 0.0,
            knockback_resistance: 0.0,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.base.is_alive && self.health > 0.0
    }

    pub fn damage(&mut self, amount: f32) {
        let mitigated = (amount * (1.0 - self.armor / (self.armor + 10.0))).max(0.0);
        self.health = (self.health - mitigated).max(0.0);
        if self.health <= 0.0 {
            self.base.kill();
        }
    }

    pub fn heal(&mut self, amount: f32) {
        self.health = (self.health + amount).min(self.max_health);
    }

    pub fn pos(&self) -> crate::math::Vec3 {
        self.base.pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn living_entity_damage() {
        let mut e = LivingEntity::new(1, crate::math::Vec3::ZERO, 20.0);
        e.damage(5.0);
        assert!((e.health - 15.0).abs() < 0.01);
        assert!(e.is_alive());
    }

    #[test]
    fn living_entity_damage_with_armor() {
        let mut e = LivingEntity::new(1, crate::math::Vec3::ZERO, 20.0);
        e.armor = 10.0; // 50% damage reduction
        e.damage(10.0);
        assert!((e.health - 15.0).abs() < 0.01);
    }

    #[test]
    fn living_entity_death() {
        let mut e = LivingEntity::new(1, crate::math::Vec3::ZERO, 10.0);
        e.damage(20.0);
        assert!(!e.is_alive());
    }

    #[test]
    fn living_entity_heal_cap() {
        let mut e = LivingEntity::new(1, crate::math::Vec3::ZERO, 20.0);
        e.damage(5.0);
        e.heal(100.0);
        assert!((e.health - 20.0).abs() < 0.01);
    }
}
