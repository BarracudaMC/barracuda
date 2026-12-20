//! Mechanics: enchanting table, anvil, grindstone, all vanilla enchantments.
//! net.minecraft.world.item.enchantment.*

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enchantment {
    Protection,
    FireProtection,
    FeatherFalling,
    BlastProtection,
    ProjectileProtection,
    Thorns,
    Respiration,
    AquaAffinity,
    DepthStrider,
    FrostWalker,
    SoulSpeed,
    Sharpness,
    Smite,
    BaneOfArthropods,
    Knockback,
    FireAspect,
    Looting,
    Efficiency,
    SilkTouch,
    Unbreaking,
    Mending,
    CurseOfBinding,
    CurseOfVanishing,
    Power,
    Punch,
    Flame,
    Infinity,
    LuckOfTheSea,
    Lure,
    Loyalty,
    Impaling,
    Riptide,
    Channeling,
    Multishot,
    QuickCharge,
    Piercing,
}

pub struct EnchantingMechanic;

impl EnchantingMechanic {
    pub fn max_level(enchantment: Enchantment) -> u32 {
        match enchantment {
            Enchantment::Sharpness | Enchantment::Protection | Enchantment::Efficiency
            | Enchantment::Power | Enchantment::FeatherFalling => 5,
            Enchantment::Mending => 1,
            Enchantment::Unbreaking => 3,
            Enchantment::FireAspect => 2,
            Enchantment::Knockback => 2,
            _ => 1,
        }
    }

    pub fn enchant_cost(level: u32) -> u32 {
        level * 5 + 10
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn max_levels() {
        assert_eq!(EnchantingMechanic::max_level(Enchantment::Sharpness), 5);
        assert_eq!(EnchantingMechanic::max_level(Enchantment::Mending), 1);
    }

    #[test]
    fn enchant_cost() {
        assert_eq!(EnchantingMechanic::enchant_cost(1), 15);
        assert_eq!(EnchantingMechanic::enchant_cost(10), 60);
    }
}
