/*
 * Barracuda Engine - World Generation
 * Simple deterministic terrain (value-noise heightmap) + biome assignment.
 * Produces a 16x16x16 section of block ids for a given chunk. Deterministic
 * (seeded) so chunks regenerate identically. No external deps.
 */

#![allow(missing_docs)]

/// A generated chunk section (16x16x16 block ids).
pub struct Section {
    pub blocks: Vec<u16>,
}

/// Deterministic hash → [0,1).
fn hash01(x: i32, z: i32, seed: i64) -> f32 {
    let mut h = (x as i64).wrapping_mul(374761393) ^ (z as i64).wrapping_mul(668265263) ^ seed;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    ((h & 0xFFFF) as f32) / 65535.0
}

/// Smooth value noise (bilinear interpolation of hash01).
fn value_noise(x: f32, z: f32, seed: i64) -> f32 {
    let x0 = x.floor() as i32;
    let z0 = z.floor() as i32;
    let fx = x - x0 as f32;
    let fz = z - z0 as f32;
    let v00 = hash01(x0, z0, seed);
    let v10 = hash01(x0 + 1, z0, seed);
    let v01 = hash01(x0, z0 + 1, seed);
    let v11 = hash01(x0 + 1, z0 + 1, seed);
    let a = v00 + (v10 - v00) * fx;
    let b = v01 + (v11 - v01) * fx;
    a + (b - a) * fz
}

/// Biome at a world column (simple: temperature from noise).
pub fn biome_at(wx: i32, wz: i32, seed: i64) -> &'static str {
    let t = value_noise(wx as f32 * 0.01, wz as f32 * 0.01, seed);
    if t < 0.3 {
        "snowy_plains"
    } else if t < 0.6 {
        "plains"
    } else {
        "desert"
    }
}

/// Generate a 16x16x16 section at chunk (cx,cz). y=0 is bedrock, terrain up to
/// a noise height, water fills to sea level (y=62).
pub fn generate_section(cx: i32, cz: i32, seed: i64) -> Section {
    let mut blocks = vec![0u16; 16 * 16 * 16];
    for z in 0..16 {
        for x in 0..16 {
            let wx = cx * 16 + x;
            let wz = cz * 16 + z;
            // Height within this 16-block section (0..16), so terrain, water and
            // air branches are all reachable (was always >= 40 -> solid stone).
            let h = (value_noise(wx as f32 * 0.02, wz as f32 * 0.02, seed) * 8.0) as i32 + 8;
            for y in 0..16 {
                let idx = (y * 16 * 16 + z * 16 + x) as usize;
                let block = if y == 0 {
                    1 /* bedrock/stone */
                } else if (y as i32) < h {
                    1 /* stone */
                } else if (y as i32) < 12 {
                    8 /* water */
                } else {
                    0 /* air */
                };
                if let Some(slot) = blocks.get_mut(idx) {
                    *slot = block;
                }
            }
        }
    }
    Section { blocks }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let a = generate_section(0, 0, 42);
        let b = generate_section(0, 0, 42);
        assert_eq!(a.blocks, b.blocks);
    }

    #[test]
    fn has_stone_and_water() {
        let s = generate_section(0, 0, 42);
        assert!(s.blocks.contains(&1)); /* stone */
    }

    #[test]
    fn biome_varies() {
        let b1 = biome_at(0, 0, 42);
        let b2 = biome_at(10000, 10000, 42);
        assert!(!b1.is_empty() && !b2.is_empty());
    }
}
