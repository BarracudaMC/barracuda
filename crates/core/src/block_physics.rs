//! Block physics: gravity, fluid flow (Hyperion-optimized, pure Rust).
//! Mirrors the C block physics patterns but in safe Rust.

use crate::math::BlockPos;

/// Block gravity types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GravityType {
    None,
    Sand,     // sand, gravel, concrete powder
    Anvil,    // falling anvil
    DragonEgg,
}

/// Block fluid types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluidType {
    None,
    Water,
    Lava,
}

/// Result of a physics tick for a block position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicsResult {
    None,
    Fall(BlockPos),      // block should fall to this position
    Flow(BlockPos),      // fluid should flow to this position
    Source(BlockPos),    // fluid source block created
    Evaporate(BlockPos), // fluid evaporated
    Break(BlockPos),     // block should break (drop item)
}

/// Block physics engine: processes gravity and fluid updates.
pub struct BlockPhysics {
    gravity_enabled: bool,
    fluid_enabled: bool,
}

impl BlockPhysics {
    pub fn new() -> Self {
        Self {
            gravity_enabled: true,
            fluid_enabled: true,
        }
    }

    pub fn with_gravity(mut self, enabled: bool) -> Self {
        self.gravity_enabled = enabled;
        self
    }

    pub fn with_fluid(mut self, enabled: bool) -> Self {
        self.fluid_enabled = enabled;
        self
    }

    /// Check if a block at `pos` should fall (gravity blocks unsupported).
    /// Returns the position it should fall to, or None.
    pub fn check_gravity(
        &self,
        pos: BlockPos,
        block_id: u16,
        is_solid_below: fn(BlockPos) -> bool,
    ) -> Option<PhysicsResult> {
        if !self.gravity_enabled {
            return None;
        }

        let gravity_type = match block_id {
            // Sand family
            12 | 13 => GravityType::Sand, // sand, red sand
            // Gravel
            13 => GravityType::Sand, // gravel (simplified ID mapping)
            // Concrete powder
            241..=255 => GravityType::Sand,
            _ => GravityType::None,
        };

        if gravity_type == GravityType::None {
            return None;
        }

        // If block below is solid, no fall.
        let below = pos.offset(0, -1, 0);
        if is_solid_below(below) {
            return None;
        }

        // Find how far it can fall.
        let mut fall_pos = pos;
        let mut current = pos;
        loop {
            let next = current.offset(0, -1, 0);
            if next.y < -64 {
                break; // world bottom
            }
            if is_solid_below(next) {
                break;
            }
            current = next;
            fall_pos = current;
        }

        if fall_pos != pos {
            Some(PhysicsResult::Fall(fall_pos))
        } else {
            None
        }
    }

    /// Simulate water flow from a source block.
    /// Returns positions where fluid should spread.
    pub fn check_water_flow(
        &self,
        pos: BlockPos,
        is_air: fn(BlockPos) -> bool,
        is_water: fn(BlockPos) -> bool,
    ) -> Vec<PhysicsResult> {
        if !self.fluid_enabled {
            return Vec::new();
        }

        let mut results = Vec::new();

        // Water flows to adjacent air blocks (down first, then sides).
        let down = pos.offset(0, -1, 0);
        if is_air(down) {
            results.push(PhysicsResult::Flow(down));
        } else if !is_water(down) {
            // Try sides
            for dx in [-1, 1] {
                for dz in [-1, 1] {
                    let side = pos.offset(dx, 0, dz);
                    if is_air(side) {
                        results.push(PhysicsResult::Flow(side));
                    }
                }
            }
        }

        results
    }

    /// Simulate lava flow (slower, shorter range than water).
    pub fn check_lava_flow(
        &self,
        pos: BlockPos,
        is_air: fn(BlockPos) -> bool,
    ) -> Vec<PhysicsResult> {
        if !self.fluid_enabled {
            return Vec::new();
        }

        let mut results = Vec::new();
        let down = pos.offset(0, -1, 0);
        if is_air(down) {
            results.push(PhysicsResult::Flow(down));
        } else {
            for dx in [-1, 1] {
                let side = pos.offset(dx, 0, 0);
                if is_air(side) {
                    results.push(PhysicsResult::Flow(side));
                }
            }
            for dz in [-1, 1] {
                let side = pos.offset(0, 0, dz);
                if is_air(side) {
                    results.push(PhysicsResult::Flow(side));
                }
            }
        }

        results
    }
}

impl Default for BlockPhysics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_sand_falls_when_unsupported() {
        let physics = BlockPhysics::new();
        // Sand block ID = 12
        let below_solid = |_pos: BlockPos| false; // nothing is solid
        let result = physics.check_gravity(BlockPos::new(0, 10, 0), 12, below_solid);
        assert!(matches!(result, Some(PhysicsResult::Fall(_))));
    }

    #[test]
    fn gravity_no_fall_when_supported() {
        let physics = BlockPhysics::new();
        let below_solid = |_pos: BlockPos| true; // everything is solid
        let result = physics.check_gravity(BlockPos::new(0, 10, 0), 12, below_solid);
        assert_eq!(result, None);
    }

    #[test]
    fn gravity_stone_no_fall() {
        let physics = BlockPhysics::new();
        let below_solid = |_pos: BlockPos| false;
        let result = physics.check_gravity(BlockPos::new(0, 10, 0), 1, below_solid); // stone
        assert_eq!(result, None);
    }

    #[test]
    fn water_flows_down() {
        let physics = BlockPhysics::new();
        let is_air = |_pos: BlockPos| true;
        let is_water = |_pos: BlockPos| false;
        let results = physics.check_water_flow(BlockPos::new(0, 10, 0), is_air, is_water);
        assert!(results
            .iter()
            .any(|r| matches!(r, PhysicsResult::Flow(BlockPos { y: 9, .. }))));
    }
}
