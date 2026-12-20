//! Mechanics: fire spread.
//! net.minecraft.world.level.block.FireBlock

use crate::math::BlockPos;

pub struct FireSpreadMechanic;

impl FireSpreadMechanic {
    pub const SPREAD_CHANCE: u32 = 10; // per tick chance

    pub fn spread_from(
        pos: BlockPos,
        is_flammable: fn(BlockPos) -> bool,
    ) -> Vec<BlockPos> {
        let mut targets = Vec::new();
        for neighbor in [
            pos.offset(1, 0, 0),
            pos.offset(-1, 0, 0),
            pos.offset(0, 1, 0),
            pos.offset(0, -1, 0),
            pos.offset(0, 0, 1),
            pos.offset(0, 0, -1),
        ] {
            if is_flammable(neighbor) {
                targets.push(neighbor);
            }
        }
        targets
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fire_spreads_to_flammable() {
        let results = FireSpreadMechanic::spread_from(
            BlockPos::new(0, 0, 0),
            |_| true,
        );
        assert_eq!(results.len(), 6);
    }
}
