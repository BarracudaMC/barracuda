//! Mechanics: combat, attack cooldown (1.9+), sweeps, shields, knockback.
//! net.minecraft.world.entity.player.Player / net.minecraft.world.entity.LivingEntity

use crate::modules::entities::living_entity::LivingEntity;

pub struct CombatMechanic;

impl CombatMechanic {
    pub const ATTACK_COOLDOWN_TICKS: u32 = 20;
    pub const SWEEP_ATTACK_MULTIPLIER: f32 = 0.5;

    pub fn can_attack(ticks_since_last_attack: u32) -> bool {
        ticks_since_last_attack >= Self::ATTACK_COOLDOWN_TICKS
    }

    pub fn apply_knockback(attacker_pos: crate::math::Vec3, victim: &mut LivingEntity, strength: f32) {
        let direction = victim.pos() - attacker_pos;
        let dist = direction.len();
        if dist > 0.0 {
            let normalized = crate::math::Vec3::new(
                direction.x / dist,
                direction.y / dist,
                direction.z / dist,
            );
            victim.base.vel = crate::math::Vec3::new(
                normalized.x * strength,
                0.2, // upward knockback
                normalized.z * strength,
            );
        }
        victim.base.on_ground = false;
    }

    pub fn sweep_damage(base_damage: f32) -> f32 {
        base_damage * Self::SWEEP_ATTACK_MULTIPLIER
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combat_cooldown() {
        assert!(!CombatMechanic::can_attack(10));
        assert!(CombatMechanic::can_attack(20));
        assert!(CombatMechanic::can_attack(100));
    }

    #[test]
    fn sweep_damage() {
        assert!((CombatMechanic::sweep_damage(10.0) - 5.0).abs() < 0.001);
    }
}
