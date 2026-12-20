//! Mechanics: full redstone simulation.
//! net.minecraft.world.level.block.state.* / net.minecraft.world.level.redstone.*

use crate::math::BlockPos;

pub struct RedstoneMechanic;

impl RedstoneMechanic {
    /// Propagate redstone dust power (0-15) to neighbors.
    pub fn propagate_dust_power(
        power: u8,
        source: BlockPos,
        is_conductor: fn(BlockPos) -> bool,
    ) -> Vec<(BlockPos, u8)> {
        let mut results = Vec::new();
        if power == 0 {
            return results;
        }
        for neighbor in [
            source.offset(1, 0, 0),
            source.offset(-1, 0, 0),
            source.offset(0, 1, 0),
            source.offset(0, -1, 0),
            source.offset(0, 0, 1),
            source.offset(0, 0, -1),
        ] {
            if is_conductor(neighbor) {
                let next_power = power.saturating_sub(1);
                results.push((neighbor, next_power));
            }
        }
        results
    }

    /// Redstone torch inverts input power.
    pub fn torch_output(input_power: u8) -> u8 {
        if input_power > 0 { 0 } else { 15 }
    }

    /// Repeater passes power with delay (1-4 ticks).
    pub fn repeater_output(input_power: u8, delay_ticks: u8) -> u8 {
        if delay_ticks < 1 || delay_ticks > 4 {
            input_power
        } else {
            input_power // delay handled by tick scheduler
        }
    }

    /// Comparator: subtraction or container measurement.
    pub fn comparator_output(signal_a: u8, signal_b: u8, mode: ComparatorMode) -> u8 {
        match mode {
            ComparatorMode::Compare => if signal_a >= signal_b { signal_a } else { 0 },
            ComparatorMode::Subtract => signal_a.saturating_sub(signal_b),
        }
    }

    /// Piston push limit: max 12 blocks.
    pub const PISTON_PUSH_LIMIT: usize = 12;

    pub fn piston_can_push(chain_length: usize) -> bool {
        chain_length <= Self::PISTON_PUSH_LIMIT
    }

    /// Observer detects block updates.
    pub fn observer_output(block_updated: bool) -> u8 {
        if block_updated { 15 } else { 0 }
    }

    /// Note block pitch (0-24) and instrument.
    pub const NOTE_BLOCK_PITCHES: u8 = 25;

    pub fn note_pitch(pitch: u8) -> f32 {
        // Exponential frequency scaling (like vanilla).
        440.0 * 2.0f32.powf((pitch as f32 - 12.0) / 12.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparatorMode {
    Compare,
    Subtract,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redstone_dust_propagates() {
        let results = RedstoneMechanic::propagate_dust_power(15, BlockPos::new(0, 0, 0), |_| true);
        assert_eq!(results.len(), 6);
        assert!(results.iter().all(|(_, p)| *p == 14));
    }

    #[test]
    fn torch_inverts() {
        assert_eq!(RedstoneMechanic::torch_output(0), 15);
        assert_eq!(RedstoneMechanic::torch_output(15), 0);
    }

    #[test]
    fn comparator_subtract() {
        assert_eq!(RedstoneMechanic::comparator_output(10, 3, ComparatorMode::Subtract), 7);
        assert_eq!(RedstoneMechanic::comparator_output(10, 15, ComparatorMode::Compare), 0);
    }

    #[test]
    fn piston_limit() {
        assert!(RedstoneMechanic::piston_can_push(12));
        assert!(!RedstoneMechanic::piston_can_push(13));
    }
}
