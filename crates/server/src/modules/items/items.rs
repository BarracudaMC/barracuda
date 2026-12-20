//! net.minecraft.world.item.Items -> items.rs
//! Item registry: all vanilla items registered here.

use crate::module::ItemRegistry;

pub fn register_all(registry: &mut ItemRegistry) {
    // Tools (all materials x all types)
    for material in ["wood", "stone", "iron", "gold", "diamond", "netherite"] {
        for tool in ["sword", "pickaxe", "axe", "shovel", "hoe"] {
            let id = format!("{}_{}", material, tool);
            registry.register(&id);
        }
    }

    // Weapons
    for weapon in ["bow", "crossbow", "trident", "fishing_rod"] {
        registry.register(weapon);
    }

    // Armor (all materials)
    for material in ["leather", "chainmail", "iron", "gold", "diamond", "netherite"] {
        for armor in ["helmet", "chestplate", "leggings", "boots"] {
            let id = format!("{}_{}", material, armor);
            registry.register(&id);
        }
    }

    // Food
    for food in ["bread", "apple", "cooked_beef", "cooked_porkchop", "cooked_chicken",
                 "cooked_mutton", "cooked_rabbit", "cooked_cod", "cooked_salmon",
                 "carrot", "potato", "beetroot", "cake", "cookie", "melon_slice",
                 "golden_apple", "enchanted_golden_apple", "golden_carrot", "suspicious_stew"] {
        registry.register(food);
    }

    // Potions
    for potion in ["potion", "splash_potion", "lingering_potion", "tipped_arrow"] {
        registry.register(potion);
    }

    // Misc
    for misc in ["book", "written_book", "writable_book", "map", "compass", "clock",
                 "spyglass", "ender_pearl", "blaze_powder", "blaze_rod", "ghast_tear",
                 "gold_nugget", "gold_ingot", "iron_ingot", "diamond", "emerald",
                 "netherite_ingot", "netherite_scrap", "ancient_debris", "totem_of_undying",
                 "elytra", "firework_rocket", "firework_star", "lead", "name_tag",
                 "saddle", "bucket", "water_bucket", "lava_bucket", "milk_bucket"] {
        registry.register(misc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_all_registers_items() {
        let mut reg = ItemRegistry::new();
        register_all(&mut reg);
        assert!(reg.get("iron_sword").is_some());
        assert!(reg.get("diamond_pickaxe").is_some());
        assert!(reg.get("bread").is_some());
        assert!(reg.get("ender_pearl").is_some());
    }
}
