//! Mechanics: health, damage sources, armor, absorption, regeneration, death.
//! net.minecraft.world.entity.attribute.* / net.minecraft.world.damagesource.DamageSource

use crate::modules::entities::living_entity::LivingEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageSource {
    Generic,
    Fall,
    Drown,
    Burn,
    Lightning,
    Explosion,
    PlayerAttack,
    MobAttack,
    Projectile,
    Suffocation,
    Starve,
    Wither,
    Void,
    Magic,
}

pub struct HealthMechanic;

impl HealthMechanic {
    pub fn apply_damage(entity: &mut crate::modules::entities::living_entity::LivingEntity, source: DamageSource, amount: f32) {
        let mitigated = match source {
            DamageSource::Generic | DamageSource::PlayerAttack | DamageSource::MobAttack => {
                amount * (1.0 - entity.armor / (entity.armor + 10.0)).max(0.0)
            }
            DamageSource::Fall => amount,
            DamageSource::Drown => amount,
            DamageSource::Burn => amount,
            DamageSource::Void => entity.max_health, // instant kill
            _ => amount,
        };
        entity.damage(mitigated);
    }

    pub fn regenerate(entity: &mut crate::modules::entities::living_entity::LivingEntity) {
        if entity.health > 0.0 && entity.health < entity.max_health {
            entity.health = (entity.health + 0.5).min(entity.max_health);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fall_damage_full() {
        let mut e = crate::modules::entities::living_entity::LivingEntity::new(1, crate::math::Vec3::ZERO, 20.0);
        HealthMechanic::apply_damage(&mut e, DamageSource::Fall, 10.0);
        assert!((e.health - 10.0).abs() < 0.01);
    }

    #[test]
    fn void_damage_kills() {
        let mut e = crate::modules::entities::living_entity::LivingEntity::new(1, crate::math::Vec3::ZERO, 20.0);
        HealthMechanic::apply_damage(&mut e, DamageSource::Void, 1.0);
        assert!(!e.is_alive());
    }
}
