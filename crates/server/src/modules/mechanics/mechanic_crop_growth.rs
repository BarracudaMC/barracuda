//! Mechanics: crop growth.
//! net.minecraft.world.level.block.CropBlock

use crate::math::BlockPos;

pub struct CropGrowthMechanic;

impl CropGrowthMechanic {
    pub const MAX_AGE: u8 = 7;

    pub fn try_grow(current_age: u8, has_water_nearby: bool) -> u8 {
        if current_age >= Self::MAX_AGE {
            return current_age;
        }
        let mut new_age = current_age + 1;
        if has_water_nearby {
            new_age = new_age.saturating_add(1);
        }
        new_age.min(Self::MAX_AGE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_grows() {
        assert_eq!(CropGrowthMechanic::try_grow(0, false), 1);
    }

    #[test]
    fn crop_grows_faster_with_water() {
        assert_eq!(CropGrowthMechanic::try_grow(0, true), 2);
    }

    #[test]
    fn crop_max_age() {
        assert_eq!(CropGrowthMechanic::try_grow(7, true), 7);
    }
}
