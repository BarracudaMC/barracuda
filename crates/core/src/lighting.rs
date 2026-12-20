//! Light propagation BFS (Hyperion-style chunk lighting).
//! Sky light and block light with dark areas for mob spawning.

use crate::math::BlockPos;
use std::collections::VecDeque;

/// Light levels: 0..=15.
pub type LightLevel = u8;

/// A chunk's lighting data: sky light and block light per block.
#[derive(Debug, Clone)]
pub struct ChunkLighting {
    sky_light: [u8; 4096],   // 16x16x16
    block_light: [u8; 4096], // 16x16x16
}

impl ChunkLighting {
    pub fn new() -> Self {
        Self {
            sky_light: [0; 4096],
            block_light: [0; 4096],
        }
    }

    pub fn idx(x: usize, y: usize, z: usize) -> usize {
        (y * 16 + z) * 16 + x
    }

    pub fn get_sky(&self, x: usize, y: usize, z: usize) -> LightLevel {
        if x >= 16 || y >= 16 || z >= 16 {
            return 0;
        }
        self.sky_light[Self::idx(x, y, z)]
    }

    pub fn set_sky(&mut self, x: usize, y: usize, z: usize, level: LightLevel) {
        if x < 16 && y < 16 && z < 16 {
            self.sky_light[Self::idx(x, y, z)] = level.min(15);
        }
    }

    pub fn get_block(&self, x: usize, y: usize, z: usize) -> LightLevel {
        if x >= 16 || y >= 16 || z >= 16 {
            return 0;
        }
        self.block_light[Self::idx(x, y, z)]
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, level: LightLevel) {
        if x < 16 && y < 16 && z < 16 {
            self.block_light[Self::idx(x, y, z)] = level.min(15);
        }
    }

    /// Propagate sky light from the top down (simplified BFS).
    /// `is_opaque` returns true if a block blocks light.
    pub fn propagate_sky_light<F>(&mut self, is_opaque: F)
    where
        F: Fn(usize, usize, usize) -> bool,
    {
        // Initialize top layer with sky light 15.
        for x in 0..16 {
            for z in 0..16 {
                let mut y = 15;
                while y > 0 && is_opaque(x, y, z) {
                    y -= 1;
                }
                self.set_sky(x, y, z, 15);
            }
        }

        // BFS downward and sideways.
        let mut queue: VecDeque<(usize, usize, usize, LightLevel)> = VecDeque::new();
        for x in 0..16 {
            for z in 0..16 {
                for y in 0..16 {
                    if self.get_sky(x, y, z) == 15 {
                        queue.push_back((x, y, z, 15));
                    }
                }
            }
        }

        while let Some((x, y, z, level)) = queue.pop_front() {
            if level == 0 {
                continue;
            }
            let next_level = level.saturating_sub(1);
            for (dx, dy, dz) in [
                (0, -1, 0),
                (0, 1, 0),
                (-1, 0, 0),
                (1, 0, 0),
                (0, 0, -1),
                (0, 0, 1),
            ] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                let nz = z as i32 + dz;
                if nx < 0 || nx >= 16 || ny < 0 || ny >= 16 || nz < 0 || nz >= 16 {
                    continue;
                }
                let nx = nx as usize;
                let ny = ny as usize;
                let nz = nz as usize;
                if is_opaque(nx, ny, nz) {
                    continue; // opaque blocks don't propagate sky light
                }
                let current = self.get_sky(nx, ny, nz);
                if current < next_level {
                    self.set_sky(nx, ny, nz, next_level);
                    queue.push_back((nx, ny, nz, next_level));
                }
            }
        }
    }

    /// Propagate block light from light sources.
    /// `light_sources` yields (x, y, z, level) for each light-emitting block.
    pub fn propagate_block_light<F, I>(&mut self, light_sources: I, is_opaque: F)
    where
        F: Fn(usize, usize, usize) -> bool,
        I: Iterator<Item = (usize, usize, usize, LightLevel)>,
    {
        let mut queue: VecDeque<(usize, usize, usize, LightLevel)> = VecDeque::new();

        for (x, y, z, level) in light_sources {
            if x < 16 && y < 16 && z < 16 {
                let current = self.get_block(x, y, z);
                if current < level {
                    self.set_block(x, y, z, level);
                    queue.push_back((x, y, z, level));
                }
            }
        }

        while let Some((x, y, z, level)) = queue.pop_front() {
            if level == 0 {
                continue;
            }
            let next_level = level.saturating_sub(1);
            for (dx, dy, dz) in [
                (0, -1, 0),
                (0, 1, 0),
                (-1, 0, 0),
                (1, 0, 0),
                (0, 0, -1),
                (0, 0, 1),
            ] {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                let nz = z as i32 + dz;
                if nx < 0 || nx >= 16 || ny < 0 || ny >= 16 || nz < 0 || nz >= 16 {
                    continue;
                }
                let nx = nx as usize;
                let ny = ny as usize;
                let nz = nz as usize;
                if is_opaque(nx, ny, nz) {
                    continue;
                }
                let current = self.get_block(nx, ny, nz);
                if current < next_level {
                    self.set_block(nx, ny, nz, next_level);
                    queue.push_back((nx, ny, nz, next_level));
                }
            }
        }
    }

    /// Returns true if mobs can spawn at (x,y,z) (light <= 7).
    pub fn can_mob_spawn(&self, x: usize, y: usize, z: usize) -> bool {
        let sky = self.get_sky(x, y, z);
        let block = self.get_block(x, y, z);
        let effective = sky.max(block);
        effective <= 7
    }
}

impl Default for ChunkLighting {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_light_propagation() {
        let mut lighting = ChunkLighting::new();
        // Nothing is opaque: sky light reaches down.
        let is_opaque = |_, _, _| false;
        lighting.propagate_sky_light(is_opaque);
        // Top layer should be 15.
        assert_eq!(lighting.get_sky(0, 15, 0), 15);
        // Lower layers should have some light.
        assert!(lighting.get_sky(0, 0, 0) > 0);
    }

    #[test]
    fn opaque_blocks_block_light() {
        let mut lighting = ChunkLighting::new();
        // Everything below y=5 is opaque.
        let is_opaque = |_, y, _| y < 5;
        lighting.propagate_sky_light(is_opaque);
        assert_eq!(lighting.get_sky(0, 5, 0), 15);
        assert_eq!(lighting.get_sky(0, 4, 0), 0);
    }

    #[test]
    fn block_light_propagation() {
        let mut lighting = ChunkLighting::new();
        let is_opaque = |_, _, _| false;
        // Torch at (5,5,5) with level 14.
        lighting.propagate_block_light(
            std::iter::once((5, 5, 5, 14)),
            is_opaque,
        );
        assert_eq!(lighting.get_block(5, 5, 5), 14);
        assert_eq!(lighting.get_block(5, 5, 6), 13);
        assert_eq!(lighting.get_block(5, 5, 10), 0); // too far
    }

    #[test]
    fn mob_spawn_dark() {
        let mut lighting = ChunkLighting::new();
        let is_opaque = |_, _, _| false;
        lighting.propagate_block_light(std::iter::empty(), is_opaque);
        // No light sources, sky light is 0 everywhere -> mobs can spawn.
        assert!(lighting.can_mob_spawn(5, 5, 5));
    }

    #[test]
    fn mob_spawn_bright() {
        let mut lighting = ChunkLighting::new();
        let is_opaque = |_, _, _| false;
        lighting.propagate_block_light(std::iter::once((5, 5, 5, 15)), is_opaque);
        assert!(!lighting.can_mob_spawn(5, 5, 5));
    }
}
