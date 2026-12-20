//! net.minecraft.world.entity.Entity -> entity.rs
//! Base entity class.

use crate::math::{AABB, BlockPos, Vec3};
use serde::{Deserialize, Serialize};

/// Base entity definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: u32,
    pub uuid: [u8; 16],
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub is_alive: bool,
    pub width: f32,
    pub height: f32,
}

impl Entity {
    pub fn new(id: u32, pos: Vec3, width: f32, height: f32) -> Self {
        Self {
            id,
            uuid: [0u8; 16],
            pos,
            vel: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: false,
            is_alive: true,
            width,
            height,
        }
    }

    pub fn aabb(&self) -> AABB {
        let half_w = self.width * 0.5;
        let half_h = self.height * 0.5;
        AABB::new(
            Vec3::new(self.pos.x - half_w, self.pos.y, self.pos.z - half_w),
            Vec3::new(self.pos.x + half_w, self.pos.y + self.height, self.pos.z + half_w),
        )
    }

    pub fn is_alive(&self) -> bool {
        self.is_alive
    }

    pub fn kill(&mut self) {
        self.is_alive = false;
    }
}

impl Default for Entity {
    fn default() -> Self {
        Self::new(0, Vec3::ZERO, 0.6, 1.8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_aabb() {
        let e = Entity::new(1, Vec3::new(0.0, 64.0, 0.0), 0.6, 1.8);
        let aabb = e.aabb();
        assert!(aabb.contains(Vec3::new(0.0, 64.0, 0.0)));
        assert!(!aabb.contains(Vec3::new(10.0, 64.0, 0.0)));
    }

    #[test]
    fn entity_kill() {
        let mut e = Entity::new(1, Vec3::ZERO, 0.6, 1.8);
        assert!(e.is_alive());
        e.kill();
        assert!(!e.is_alive());
    }
}
