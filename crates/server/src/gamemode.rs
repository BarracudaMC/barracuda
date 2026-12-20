//! Gamemode framework (`.luamc`-only developer experience).
//! Gamemodes attach modules; developers write only gamemode logic in `.luamc`.

use crate::module::{ModuleLoader, ModuleCtx};

/// Mechanics flags for a gamemode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mechanics {
    pub pvp: bool,
    pub pve: bool,
    pub creative: bool,
    pub keep_inventory: bool,
    pub hunger: bool,
    pub flight: bool,
    pub spectator: bool,
    pub build: bool,
    pub break_blocks: bool,
    pub place_blocks: bool,
    pub mob_spawning: bool,
    pub natural_regeneration: bool,
}

impl Default for Mechanics {
    fn default() -> Self {
        Self {
            pvp: true,
            pve: true,
            creative: false,
            keep_inventory: false,
            hunger: true,
            flight: false,
            spectator: false,
            build: true,
            break_blocks: true,
            place_blocks: true,
            mob_spawning: true,
            natural_regeneration: true,
        }
    }
}

impl Mechanics {
    pub fn tick(&mut self, delta_ms: u32) {
        let _ = delta_ms;
        // Gamemode mechanics tick logic goes here
    }
}

/// A gamemode definition.
pub struct Gamemode {
    pub id: String,
    pub name: String,
    pub modules: Vec<String>,
    pub mechanics: Mechanics,
}

impl Gamemode {
    pub fn survival() -> Self {
        Self {
            id: "survival".to_string(),
            name: "Survival".to_string(),
            modules: vec![
                "minecraft:block_ore".to_string(),
                "minecraft:block_wood".to_string(),
                "minecraft:block_stone".to_string(),
                "minecraft:block_functional".to_string(),
                "minecraft:block_redstone".to_string(),
                "minecraft:block_decoration".to_string(),
                "minecraft:block_nature".to_string(),
                "minecraft:block_fluid".to_string(),
                "minecraft:block_mechanic".to_string(),
                "minecraft:block_nether_end".to_string(),
                "minecraft:item_tools".to_string(),
                "minecraft:item_weapons".to_string(),
                "minecraft:item_armor".to_string(),
                "minecraft:item_food".to_string(),
                "minecraft:item_potion".to_string(),
                "minecraft:item_misc".to_string(),
                "minecraft:entity_player".to_string(),
                "minecraft:entity_mob_passive".to_string(),
                "minecraft:entity_mob_hostile".to_string(),
                "minecraft:entity_mob_boss".to_string(),
                "minecraft:entity_mob_ambient".to_string(),
                "minecraft:entity_mob_utility".to_string(),
                "minecraft:entity_projectile".to_string(),
                "minecraft:entity_item".to_string(),
                "minecraft:entity_vehicle".to_string(),
                "minecraft:ai_passive".to_string(),
                "minecraft:ai_hostile_melee".to_string(),
                "minecraft:ai_hostile_ranged".to_string(),
                "minecraft:ai_creeper".to_string(),
                "minecraft:ai_phantom".to_string(),
                "minecraft:ai_warden".to_string(),
                "minecraft:ai_shulker".to_string(),
                "minecraft:ai_boss_dragon".to_string(),
                "minecraft:ai_boss_wither".to_string(),
                "minecraft:ai_villager".to_string(),
                "minecraft:ai_all_mobs".to_string(),
                "minecraft:mechanic_health".to_string(),
                "minecraft:mechanic_hunger".to_string(),
                "minecraft:mechanic_xp".to_string(),
                "minecraft:mechanic_combat".to_string(),
                "minecraft:mechanic_crafting".to_string(),
                "minecraft:mechanic_enchanting".to_string(),
                "minecraft:mechanic_brewing".to_string(),
                "minecraft:mechanic_redstone_full".to_string(),
                "minecraft:mechanic_time_weather".to_string(),
                "minecraft:mechanic_inventory".to_string(),
                "minecraft:mechanic_advancements".to_string(),
                "minecraft:mechanic_statistics".to_string(),
                "minecraft:mechanic_physics".to_string(),
                "minecraft:mechanic_block_tick".to_string(),
                "minecraft:mechanic_fluid_flow".to_string(),
                "minecraft:mechanic_fire_spread".to_string(),
                "minecraft:mechanic_leaf_decay".to_string(),
                "minecraft:mechanic_crop_growth".to_string(),
                "minecraft:mechanic_ice_melt".to_string(),
                "minecraft:world_dimension".to_string(),
                "minecraft:world_biome".to_string(),
                "minecraft:world_gen_terrain".to_string(),
                "minecraft:world_gen_features".to_string(),
                "minecraft:world_gen_structures".to_string(),
                "minecraft:world_lighting".to_string(),
                "minecraft:world_mob_spawning".to_string(),
            ],
            mechanics: Mechanics::default(),
        }
    }

    pub fn creative() -> Self {
        let mut m = Self::survival();
        m.id = "creative".to_string();
        m.name = "Creative".to_string();
        m.mechanics = Mechanics {
            creative: true,
            flight: true,
            hunger: false,
            natural_regeneration: false,
            ..Default::default()
        };
        m
    }

    pub fn adventure() -> Self {
        let mut m = Self::survival();
        m.id = "adventure".to_string();
        m.name = "Adventure".to_string();
        m.mechanics = Mechanics {
            break_blocks: false,
            place_blocks: false,
            ..Default::default()
        };
        m
    }

    pub fn spectator() -> Self {
        let mut m = Self::survival();
        m.id = "spectator".to_string();
        m.name = "Spectator".to_string();
        m.mechanics = Mechanics {
            spectator: true,
            flight: true,
            pvp: false,
            pve: false,
            build: false,
            break_blocks: false,
            place_blocks: false,
            hunger: false,
            ..Default::default()
        };
        m
    }

    /// BedWars gamemode: attaches only relevant modules.
    pub fn bedwars() -> Self {
        Self {
            id: "bedwars".to_string(),
            name: "BedWars".to_string(),
            modules: vec![
                "minecraft:block_functional".to_string(),
                "minecraft:block_mechanic".to_string(),
                "minecraft:block_decoration".to_string(),
                "minecraft:item_tools".to_string(),
                "minecraft:item_weapons".to_string(),
                "minecraft:item_armor".to_string(),
                "minecraft:item_food".to_string(),
                "minecraft:entity_player".to_string(),
                "minecraft:mechanic_health".to_string(),
                "minecraft:mechanic_hunger".to_string(),
                "minecraft:mechanic_combat".to_string(),
                "minecraft:mechanic_inventory".to_string(),
                "minecraft:mechanic_physics".to_string(),
            ],
            mechanics: Mechanics {
                pvp: true,
                pve: false,
                creative: false,
                keep_inventory: false,
                hunger: true,
                flight: false,
                spectator: false,
                build: false,
                break_blocks: false,
                place_blocks: false,
                mob_spawning: false,
                natural_regeneration: true,
            },
        }
    }

    /// SkyBlock gamemode: limited world, island-based.
    pub fn skyblock() -> Self {
        let mut m = Self::survival();
        m.id = "skyblock".to_string();
        m.name = "SkyBlock".to_string();
        m.mechanics = Mechanics {
            mob_spawning: false,
            ..Default::default()
        };
        m
    }

    /// Duels gamemode: 1v1 arena.
    pub fn duels() -> Self {
        let mut m = Self::survival();
        m.id = "duels".to_string();
        m.name = "Duels".to_string();
        m.mechanics = Mechanics {
            pve: false,
            mob_spawning: false,
            keep_inventory: true,
            ..Default::default()
        };
        m
    }
}

/// Gamemode manager: registers and switches gamemodes.
pub struct GamemodeManager {
    gamemodes: std::collections::HashMap<String, Gamemode>,
    default_id: String,
}

impl GamemodeManager {
    pub fn new() -> Self {
        let mut gm = std::collections::HashMap::new();
        gm.insert("survival".to_string(), Gamemode::survival());
        gm.insert("creative".to_string(), Gamemode::creative());
        gm.insert("adventure".to_string(), Gamemode::adventure());
        gm.insert("spectator".to_string(), Gamemode::spectator());
        gm.insert("bedwars".to_string(), Gamemode::bedwars());
        gm.insert("skyblock".to_string(), Gamemode::skyblock());
        gm.insert("duels".to_string(), Gamemode::duels());

        Self {
            gamemodes: gm,
            default_id: "survival".to_string(),
        }
    }

    pub fn register(&mut self, gamemode: Gamemode) {
        self.gamemodes.insert(gamemode.id.clone(), gamemode);
    }

    pub fn get(&self, id: &str) -> Option<&Gamemode> {
        self.gamemodes.get(id)
    }

    pub fn default(&self) -> &Gamemode {
        self.gamemodes.get(&self.default_id).unwrap()
    }

    pub fn set_default(&mut self, id: &str) {
        self.default_id = id.to_string();
    }

    pub fn names(&self) -> Vec<String> {
        self.gamemodes.keys().cloned().collect()
    }
}

impl GamemodeManager {
    pub fn with_defaults() -> Self {
        Self::new()
    }

    pub fn tick(&mut self, delta_ms: u32) {
        let _ = delta_ms;
        // Gamemode-specific tick logic can be added here
    }
}

impl Default for GamemodeManager {
    fn default() -> Self {
        Self::new()
    }
}
