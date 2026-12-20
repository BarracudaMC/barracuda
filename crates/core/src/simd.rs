//! SIMD math and chunk meshing helpers.
//! Scalar implementation (portable-simd not on crates.io; scalar math is used).

use crate::math::Vec3;

/// Dot product of two Vec3.
pub fn simd_dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// Squared distance between two Vec3.
pub fn simd_dist_sq(a: Vec3, b: Vec3) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    dx * dx + dy * dy + dz * dz
}

/// Generated chunk mesh stats.
pub struct ChunkMesh {
    pub vertex_count: u32,
    pub index_count: u32,
}

impl ChunkMesh {
    pub fn empty() -> Self {
        Self {
            vertex_count: 0,
            index_count: 0,
        }
    }
}

/// Generate a mesh for a 16x16x16 block section.
/// `blocks` is a flat array of 4096 block states.
pub fn mesh_generate(blocks: &[u16; 4096]) -> ChunkMesh {
    let mut vertex_count: u32 = 0;
    let mut index_count: u32 = 0;

    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let idx = (y * 16 + z) * 16 + x;
                if blocks[idx] == 0 {
                    continue;
                }
                let is_solid = |nx: i32, ny: i32, nz: i32| -> bool {
                    if nx < 0 || nx >= 16 || ny < 0 || ny >= 16 || nz < 0 || nz >= 16 {
                        return false;
                    }
                    let nidx = (ny as usize * 16 + nz as usize) * 16 + nx as usize;
                    blocks[nidx] != 0
                };

                if !is_solid(x as i32 - 1, y as i32, z as i32) {
                    vertex_count += 4;
                    index_count += 6;
                }
                if !is_solid(x as i32 + 1, y as i32, z as i32) {
                    vertex_count += 4;
                    index_count += 6;
                }
                if !is_solid(x as i32, y as i32 - 1, z as i32) {
                    vertex_count += 4;
                    index_count += 6;
                }
                if !is_solid(x as i32, y as i32 + 1, z as i32) {
                    vertex_count += 4;
                    index_count += 6;
                }
                if !is_solid(x as i32, y as i32, z as i32 - 1) {
                    vertex_count += 4;
                    index_count += 6;
                }
                if !is_solid(x as i32, y as i32, z as i32 + 1) {
                    vertex_count += 4;
                    index_count += 6;
                }
            }
        }
    }

    ChunkMesh {
        vertex_count,
        index_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simd_dot_and_dist() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert!((simd_dot(a, b) - 32.0).abs() < 0.001);
        assert!((simd_dist_sq(a, b) - 27.0).abs() < 0.001);
    }

    #[test]
    fn mesh_empty_air() {
        let blocks = [0u16; 4096];
        let mesh = mesh_generate(&blocks);
        assert_eq!(mesh.vertex_count, 0);
        assert_eq!(mesh.index_count, 0);
    }

    #[test]
    fn mesh_single_block() {
        let mut blocks = [0u16; 4096];
        blocks[0] = 1;
        let mesh = mesh_generate(&blocks);
        assert_eq!(mesh.vertex_count, 12);
        assert_eq!(mesh.index_count, 18);
    }
}
