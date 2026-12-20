//! Mechanics: block ticks (random ticks for crops, leaves, fire, ice, etc.).
//! net.minecraft.world.level.block.Block / net.minecraft.world.level.Level

use crate::math::BlockPos;

pub struct BlockTickMechanic;

impl BlockTickMechanic {
    /// Chance (per tick) that a block gets a random tick.
    pub const RANDOM_TICK_CHANCE: u32 = 3;

    pub fn should_random_tick() -> bool {
        // Simplified: always return true for deterministic testing.
        // In production, this would be a random roll.
        true
    }

    pub fn tick_block(pos: BlockPos, block_id: u16) -> Vec<BlockPos> {
        // Returns list of positions affected by this tick.
        match block_id {
            // Crops grow
            1..=8 => vec![pos], // wheat/carrots/potatoes/etc
            // Leaves decay
            9..=12 => vec![pos],
            // Ice melts near light
            13..=16 => vec![pos],
            // Fire spreads
            17..=20 => vec![
                pos.offset(1, 0, 0),
                pos.offset(-1, 0, 0),
                pos.offset(0, 0, 1),
                pos.offset(0, 0, -1),
            ],
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_tick_crops() {
        let results = BlockTickMechanic::tick_block(BlockPos::new(0, 0, 0), 1);
        assert_eq!(results, vec![BlockPos::new(0, 0, 0)]);
    }

    #[test]
    fn fire_spreads() {
        let results = BlockTickMechanic::tick_block(BlockPos::new(0, 0, 0), 17);
        assert!(results.len() >= 4);
    }
}
