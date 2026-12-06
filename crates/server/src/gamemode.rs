/*
 * Barracuda Engine - Multi-gamemode network.
 *
 * One server instance can host many gamemodes, each with distinct mechanics
 * (survival, creative, pvp, skyblock, ...). Players are assigned a mode on join
 * and can switch with `/mode <name>`. Toggle with `gamemodes_enabled` in config.
 *
 * The mechanic flags are the single source of truth the rest of the engine
 * reads (combat, hunger, flight, inventory) instead of hardcoding "survival".
 */

#![allow(missing_docs)]

use std::collections::HashMap;

/// Per-mode mechanics. Everything the engine branches on lives here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mechanics {
    /// Players can deal/take damage from each other.
    pub pvp: bool,
    /// Mobs are hostile and spawn.
    pub pve: bool,
    /// Creative flight + instant break + infinite blocks.
    pub creative: bool,
    /// Keep inventory on death.
    pub keep_inventory: bool,
    /// Hunger drains and heals.
    pub hunger: bool,
    /// Allow flight (creative or granted).
    pub flight: bool,
}

impl Mechanics {
    const fn survival() -> Self {
        Self {
            pvp: true,
            pve: true,
            creative: false,
            keep_inventory: false,
            hunger: true,
            flight: false,
        }
    }
    const fn creative() -> Self {
        Self {
            pvp: false,
            pve: false,
            creative: true,
            keep_inventory: true,
            hunger: false,
            flight: true,
        }
    }
    const fn adventure() -> Self {
        Self {
            pvp: false,
            pve: true,
            creative: false,
            keep_inventory: true,
            hunger: true,
            flight: false,
        }
    }
    const fn pvp() -> Self {
        Self {
            pvp: true,
            pve: false,
            creative: false,
            keep_inventory: false,
            hunger: true,
            flight: false,
        }
    }
    const fn skyblock() -> Self {
        Self {
            pvp: false,
            pve: true,
            creative: false,
            keep_inventory: true,
            hunger: true,
            flight: false,
        }
    }
}

/// A named gamemode with an id (sent in Join Game) and mechanics.
#[derive(Debug, Clone)]
pub struct Gamemode {
    pub name: String,
    pub id: u32,
    pub mechanics: Mechanics,
}

/// Registry of gamemodes for one instance (the "big network").
#[derive(Debug, Clone)]
pub struct GamemodeManager {
    modes: Vec<Gamemode>,
    by_name: HashMap<String, u32>,
    default: String,
}

impl Default for GamemodeManager {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl GamemodeManager {
    /// Built-in modes: survival(0), creative(1), adventure(2), pvp(3), skyblock(4).
    pub fn with_defaults() -> Self {
        let modes = vec![
            Gamemode {
                name: "survival".into(),
                id: 0,
                mechanics: Mechanics::survival(),
            },
            Gamemode {
                name: "creative".into(),
                id: 1,
                mechanics: Mechanics::creative(),
            },
            Gamemode {
                name: "adventure".into(),
                id: 2,
                mechanics: Mechanics::adventure(),
            },
            Gamemode {
                name: "pvp".into(),
                id: 3,
                mechanics: Mechanics::pvp(),
            },
            Gamemode {
                name: "skyblock".into(),
                id: 4,
                mechanics: Mechanics::skyblock(),
            },
        ];
        let by_name = modes.iter().map(|m| (m.name.clone(), m.id)).collect();
        Self {
            modes,
            by_name,
            default: "survival".into(),
        }
    }

    /// Set the default mode name (must exist).
    pub fn set_default(&mut self, name: &str) {
        if self.by_name.contains_key(name) {
            self.default = name.to_string();
        }
    }

    /// Resolve a mode by name.
    pub fn get(&self, name: &str) -> Option<&Gamemode> {
        let id = self.by_name.get(name)?;
        self.modes.iter().find(|m| m.id == *id)
    }

    /// The default mode.
    pub fn default_mode(&self) -> &Gamemode {
        self.get(&self.default).unwrap_or(&self.modes[0])
    }

    /// List mode names (for `/mode list`).
    pub fn names(&self) -> Vec<&str> {
        self.modes.iter().map(|m| m.name.as_str()).collect()
    }

    /// Mechanics for a mode name (falls back to default).
    pub fn mechanics(&self, name: &str) -> Mechanics {
        self.get(name)
            .map(|m| m.mechanics)
            .unwrap_or_else(|| self.default_mode().mechanics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_present() {
        let m = GamemodeManager::with_defaults();
        assert_eq!(m.names().len(), 5);
        assert_eq!(m.default_mode().name, "survival");
        assert!(m.mechanics("creative").creative);
        assert!(m.mechanics("pvp").pvp);
    }

    #[test]
    fn unknown_falls_back() {
        let m = GamemodeManager::with_defaults();
        assert_eq!(m.mechanics("nope").pvp, m.default_mode().mechanics.pvp);
    }
}
