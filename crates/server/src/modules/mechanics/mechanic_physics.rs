//! Mechanics: physics - gravity, collision, movement, fluids.
//! net.minecraft.world.entity.Mover / net.minecraft.world.level.block.state.*

use crate::math::{AABB, Vec3};

pub struct PhysicsMechanic;

impl PhysicsMechanic {
    pub const GRAVITY: f32 = 0.08;
    pub const TERMINAL_VELOCITY: f32 = 0.3;
    pub const WALK_SPEED: f32 = 0.1;
    pub const SPRINT_SPEED: f32 = 0.13;

    pub fn apply_gravity(vel: &mut Vec3, on_ground: bool) {
        if !on_ground {
            vel.y -= Self::GRAVITY;
            if vel.y < -Self::TERMINAL_VELOCITY {
                vel.y = -Self::TERMINAL_VELOCITY;
            }
        }
    }

    pub fn apply_friction(vel: &mut Vec3) {
        vel.x *= 0.91;
        vel.z *= 0.91;
        if vel.x.abs() < 0.005 { vel.x = 0.0; }
        if vel.z.abs() < 0.005 { vel.z = 0.0; }
    }

    pub fn move_entity(pos: &mut Vec3, vel: &Vec3) {
        pos.x += vel.x;
        pos.y += vel.y;
        pos.z += vel.z;
    }

    pub fn aabb_collides(
        entity_aabb: &AABB,
        block_aabb: &AABB,
    ) -> bool {
        entity_aabb.intersects(block_aabb)
    }

    pub fn fluid_buoyancy(vel: &mut Vec3, in_water: bool, in_lava: bool) {
        if in_water {
            vel.y += 0.04; // upward buoyancy
            vel.x *= 0.8;
            vel.z *= 0.8;
        }
        if in_lava {
            vel.y -= 0.02;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec3;
    #[test]
    fn gravity_applies() {
        let mut vel = Vec3::new(0.0, 0.0, 0.0);
        PhysicsMechanic::apply_gravity(&mut vel, false);
        assert!(vel.y < 0.0);
    }

    #[test]
    fn gravity_clamps_terminal() {
        let mut vel = Vec3::new(0.0, -10.0, 0.0);
        for _ in 0..100 { PhysicsMechanic::apply_gravity(&mut vel, false); }
        assert!(vel.y >= -PhysicsMechanic::TERMINAL_VELOCITY - 0.01);
    }

    #[test]
    fn friction_slows() {
        let mut vel = Vec3::new(1.0, 0.0, 1.0);
        PhysicsMechanic::apply_friction(&mut vel);
        assert!(vel.x < 1.0);
        assert!(vel.z < 1.0);
    }

    #[test]
    fn water_buoyancy() {
        let mut vel = Vec3::new(0.0, -0.1, 0.0);
        PhysicsMechanic::fluid_buoyancy(&mut vel, true, false);
        assert!(vel.y > -0.1);
    }
}
