//! Mechanics: ice melt.
//! net.minecraft.world.level.block.IceBlock

use crate::math::BlockPos;

pub struct IceMeltMechanic;

impl IceMeltMechanic {
    pub fn should_melt(
        pos: BlockPos,
        light_level: u8,
        is_near_heat_source: bool,
    ) -> bool {
        if light_level > 11 || is_near_heat_source {
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ice_melts_in_light() {
        assert!(IceMeltMechanic::should_melt(BlockPos::new(0, 0, 0), 12, false));
    }

    #[test]
    fn ice_does_not_melt_in_dark() {
        assert!(!IceMeltMechanic::should_melt(BlockPos::new(0, 0, 0), 5, false));
    }

    #[test]
    fn ice_melts_near_heat() {
        assert!(IceMeltMechanic::should_melt(BlockPos::new(0, 0, 0), 5, true));
    }
}
