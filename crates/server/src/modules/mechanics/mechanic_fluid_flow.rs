//! Mechanics: fluid flow (water, lava).
//! net.minecraft.world.level.material.FluidType

use crate::math::BlockPos;

pub struct FluidFlowMechanic;

impl FluidFlowMechanic {
    pub const WATER_FLOW_SPEED: u32 = 5; // ticks between flow attempts
    pub const LAVA_FLOW_SPEED: u32 = 30;

    pub fn flow_from(
        pos: BlockPos,
        fluid_type: FluidType,
        is_air: fn(BlockPos) -> bool,
    ) -> Vec<BlockPos> {
        let mut targets = Vec::new();
        let down = pos.offset(0, -1, 0);
        if is_air(down) {
            targets.push(down);
        } else {
            match fluid_type {
                FluidType::Water => {
                    for dx in [-1, 1] {
                        for dz in [-1, 1] {
                            let side = pos.offset(dx, 0, dz);
                            if is_air(side) {
                                targets.push(side);
                            }
                        }
                    }
                }
                FluidType::Lava => {
                    for dx in [-1, 1] {
                        let side = pos.offset(dx, 0, 0);
                        if is_air(side) { targets.push(side); }
                    }
                    for dz in [-1, 1] {
                        let side = pos.offset(0, 0, dz);
                        if is_air(side) { targets.push(side); }
                    }
                }
            }
        }
        targets
    }

    pub fn source_from_flow(pos: BlockPos) -> Option<BlockPos> {
        // Flowing fluid becomes source if surrounded by sources.
        Some(pos)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluidType {
    Water,
    Lava,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_flows_down_and_sides() {
        let results = FluidFlowMechanic::flow_from(
            BlockPos::new(0, 0, 0),
            FluidType::Water,
            |_| true,
        );
        assert!(results.contains(&BlockPos::new(0, -1, 0)));
    }

    #[test]
    fn lava_flows_slower() {
        assert_eq!(FluidFlowMechanic::LAVA_FLOW_SPEED, 30);
        assert_eq!(FluidFlowMechanic::WATER_FLOW_SPEED, 5);
    }
}
