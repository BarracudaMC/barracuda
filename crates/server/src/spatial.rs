/*
 * Barracuda Engine - Spatial Grid (Rust)
 * Uniform grid for O(N) entity insertion and O(k) radius queries. Mirrors the
 * C `bc_spatial` for engine-side use (entity tracker, PvP, mob AI).
 */

#![allow(missing_docs)]

use std::collections::HashMap;

/// A uniform spatial grid.
pub struct SpatialGrid {
    cell_size: f32,
    dim: i32,
    cells: HashMap<(i32, i32, i32), Vec<u32>>,
}

impl SpatialGrid {
    /// Create a grid with `cell_size` blocks per cell and `dim` cells per axis.
    pub fn new(cell_size: f32, dim: i32) -> Self {
        Self {
            cell_size: if cell_size > 0.0 { cell_size } else { 16.0 },
            dim: if dim > 0 { dim } else { 64 },
            cells: HashMap::new(),
        }
    }

    fn cell(&self, x: f32, y: f32, z: f32) -> (i32, i32, i32) {
        let ix = (x / self.cell_size).floor() as i32;
        let iy = (y / self.cell_size).floor() as i32;
        let iz = (z / self.cell_size).floor() as i32;
        (
            ix.clamp(0, self.dim - 1),
            iy.clamp(0, self.dim - 1),
            iz.clamp(0, self.dim - 1),
        )
    }

    /// Clear all cells.
    pub fn clear(&mut self) {
        self.cells.clear();
    }

    /// Insert an entity id at a position.
    pub fn insert(&mut self, id: u32, x: f32, y: f32, z: f32) {
        self.cells.entry(self.cell(x, y, z)).or_default().push(id);
    }

    /// Query ids within `radius` of (x,y,z) into `out`. Returns count.
    pub fn query(&self, x: f32, y: f32, z: f32, radius: f32, out: &mut Vec<u32>) {
        out.clear();
        let r = (radius / self.cell_size).ceil() as i32;
        let (cx, cy, cz) = self.cell(x, y, z);
        for dz in -r..=r {
            for dy in -r..=r {
                for dx in -r..=r {
                    if let Some(v) = self.cells.get(&(cx + dx, cy + dy, cz + dz)) {
                        out.extend_from_slice(v);
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_query() {
        let mut g = SpatialGrid::new(16.0, 64);
        g.insert(1, 0.0, 0.0, 0.0);
        g.insert(2, 100.0, 0.0, 0.0);
        let mut out = Vec::new();
        g.query(0.0, 0.0, 0.0, 8.0, &mut out);
        assert!(out.contains(&1));
        assert!(!out.contains(&2));
    }
}
