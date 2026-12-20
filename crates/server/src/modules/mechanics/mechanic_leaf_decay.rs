//! Mechanics: leaf decay.
//! net.minecraft.world.level.block.LeavesBlock

use crate::math::BlockPos;

pub struct LeafDecayMechanic;

impl LeafDecayMechanic {
    pub fn should_decay(
        pos: BlockPos,
        has_log_nearby: fn(BlockPos) -> bool,
    ) -> bool {
        // Leaves decay if no log within 4 blocks.
        !has_log_nearby(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaves_decay_without_log() {
        assert!(LeafDecayMechanic::should_decay(BlockPos::new(0, 0, 0), |_| false));
    }

    #[test]
    fn leaves_do_not_decay_with_log() {
        assert!(!LeafDecayMechanic::should_decay(BlockPos::new(0, 0, 0), |_| true));
    }
}
