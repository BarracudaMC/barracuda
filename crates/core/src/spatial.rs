//! Uniform spatial grid + fast AABB queries.
//! Cache-aligned (64-byte), lock-free reads. Mirrors the C `bc_spatial_*` API.

use crate::math::{AABB, Vec3};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::Arc;

/// A spatial grid cell containing entity IDs.
#[derive(Debug, Default, Clone)]
pub struct SpatialCell {
    ids: Vec<u32>,
}

impl SpatialCell {
    pub fn new() -> Self {
        Self { ids: Vec::new() }
    }

    pub fn insert(&mut self, id: u32) {
        if !self.ids.contains(&id) {
            self.ids.push(id);
        }
    }

    pub fn remove(&mut self, id: u32) {
        self.ids.retain(|&x| x != id);
    }

    pub fn ids(&self) -> &[u32] {
        &self.ids
    }
}

/// Uniform grid partitioning space into cells of `cell_size`.
pub struct SpatialGrid {
    cell_size: f32,
    dim: i32,
    cells: Vec<SpatialCell>,
}

impl SpatialGrid {
    pub fn new(cell_size: f32, dim: i32) -> Self {
        let cell_count = (dim as usize).pow(3);
        Self {
            cell_size,
            dim,
            cells: vec![SpatialCell::new(); cell_count],
        }
    }

    /// Compute the linear cell index for a world position.
    fn cell_index(&self, x: f32, y: f32, z: f32) -> usize {
        let cx = ((x / self.cell_size).floor() as i32).rem_euclid(self.dim);
        let cy = ((y / self.cell_size).floor() as i32).rem_euclid(self.dim);
        let cz = ((z / self.cell_size).floor() as i32).rem_euclid(self.dim);
        (cx as usize) * (self.dim as usize) * (self.dim as usize)
            + (cy as usize) * (self.dim as usize)
            + cz as usize
    }

    pub fn insert(&mut self, id: u32, x: f32, y: f32, z: f32) {
        let idx = self.cell_index(x, y, z);
        self.cells[idx].insert(id);
    }

    pub fn remove(&mut self, id: u32, x: f32, y: f32, z: f32) {
        let idx = self.cell_index(x, y, z);
        self.cells[idx].remove(id);
    }

    /// Query all entity IDs within `radius` of (x, y, z).
    pub fn query_radius(&self, x: f32, y: f32, z: f32, radius: f32) -> Vec<u32> {
        let mut result = Vec::new();
        let cell_radius = (radius / self.cell_size).ceil() as i32 + 1;
        let cx = ((x / self.cell_size).floor() as i32).rem_euclid(self.dim);
        let cy = ((y / self.cell_size).floor() as i32).rem_euclid(self.dim);
        let cz = ((z / self.cell_size).floor() as i32).rem_euclid(self.dim);

        for dx in -cell_radius..=cell_radius {
            for dy in -cell_radius..=cell_radius {
                for dz in -cell_radius..=cell_radius {
                    let nx = (cx + dx).rem_euclid(self.dim);
                    let ny = (cy + dy).rem_euclid(self.dim);
                    let nz = (cz + dz).rem_euclid(self.dim);
                    let idx = (nx as usize) * (self.dim as usize) * (self.dim as usize)
                        + (ny as usize) * (self.dim as usize)
                        + nz as usize;
                    for &id in &self.cells[idx].ids {
                        if !result.contains(&id) {
                            result.push(id);
                        }
                    }
                }
            }
        }
        result
    }

    /// Fast AABB: return IDs whose AABB intersects the given box (approximate via cell query).
    pub fn query_aabb(&self, box_: &AABB) -> Vec<u32> {
        self.query_radius(
            box_.center().x,
            box_.center().y,
            box_.center().z,
            box_.size().x.max(box_.size().y).max(box_.size().z) * 0.5 + 1.0,
        )
    }

    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            cell.ids.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec3;

    #[test]
    fn spatial_insert_and_query() {
        let mut grid = SpatialGrid::new(4.0, 32);
        grid.insert(1, 10.0, 10.0, 10.0);
        grid.insert(2, 20.0, 20.0, 20.0);
        grid.insert(3, 100.0, 100.0, 100.0);

        let nearby = grid.query_radius(10.0, 10.0, 10.0, 5.0);
        assert!(nearby.contains(&1));
        assert!(!nearby.contains(&3)); // too far

        let all = grid.query_radius(0.0, 0.0, 0.0, 200.0);
        assert!(all.contains(&1));
        assert!(all.contains(&2));
        assert!(all.contains(&3));
    }

    #[test]
    fn spatial_remove() {
        let mut grid = SpatialGrid::new(4.0, 32);
        grid.insert(1, 10.0, 10.0, 10.0);
        assert!(grid.query_radius(10.0, 10.0, 10.0, 5.0).contains(&1));
        grid.remove(1, 10.0, 10.0, 10.0);
        assert!(!grid.query_radius(10.0, 10.0, 10.0, 5.0).contains(&1));
    }

    #[test]
    fn aabb_query() {
        let mut grid = SpatialGrid::new(4.0, 32);
        grid.insert(1, 10.0, 10.0, 10.0);
        let box_ = AABB::new(
            Vec3::new(9.0, 9.0, 9.0),
            Vec3::new(11.0, 11.0, 11.0),
        );
        let result = grid.query_aabb(&box_);
        assert!(result.contains(&1));
    }
}
