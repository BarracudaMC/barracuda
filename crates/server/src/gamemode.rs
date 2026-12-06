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
    /// Spectator: invisible, noclip, no interaction.
    pub spectator: bool,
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
            spectator: false,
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
            spectator: false,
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
            spectator: false,
        }
    }
    const fn spectator() -> Self {
        Self {
            pvp: false,
            pve: false,
            creative: false,
            keep_inventory: true,
            hunger: false,
            flight: true,
            spectator: true,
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
    default: Gamemode,
}

impl Default for GamemodeManager {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl GamemodeManager {
    /// Built-in vanilla modes: survival(0), creative(1), adventure(2),
    /// spectator(3). Custom modes (bedwars, guilds, ...) are registered at
    /// runtime from `.luamc` scripts via `barracuda.register_gamemode`.
    pub fn with_defaults() -> Self {
        let survival = Gamemode {
            name: "survival".into(),
            id: 0,
            mechanics: Mechanics::survival(),
        };
        let default = survival.clone();
        let modes = vec![
            survival,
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
                name: "spectator".into(),
                id: 3,
                mechanics: Mechanics::spectator(),
            },
        ];
        let by_name = modes.iter().map(|m| (m.name.clone(), m.id)).collect();
        Self {
            modes,
            by_name,
            default,
        }
    }

    /// Register a custom gamemode at runtime (from Lua). Returns its new id.
    /// Re-registering an existing name updates its mechanics.
    pub fn register(&mut self, name: &str, mechanics: Mechanics) -> u32 {
        if let Some(existing) = self.get_mut(name) {
            existing.mechanics = mechanics;
            return existing.id;
        }
        let id = self.modes.len() as u32;
        self.modes.push(Gamemode {
            name: name.to_string(),
            id,
            mechanics,
        });
        self.by_name.insert(name.to_string(), id);
        id
    }

    /// Look up a mode by name for mutation.
    fn get_mut(&mut self, name: &str) -> Option<&mut Gamemode> {
        let id = *self.by_name.get(name)?;
        self.modes.iter_mut().find(|m| m.id == id)
    }

    /// Set the default mode name (must exist).
    pub fn set_default(&mut self, name: &str) {
        if let Some(m) = self.get(name) {
            self.default = m.clone();
        }
    }

    /// Resolve a mode by name.
    pub fn get(&self, name: &str) -> Option<&Gamemode> {
        let id = self.by_name.get(name)?;
        self.modes.iter().find(|m| m.id == *id)
    }

    /// The default mode.
    pub fn default_mode(&self) -> &Gamemode {
        &self.default
    }

    /// List mode names (for `/mode list`).
    pub fn names(&self) -> Vec<&str> {
        self.modes.iter().map(|m| m.name.as_str()).collect()
    }

    /// Mechanics for a mode name (falls back to default).
    pub fn mechanics(&self, name: &str) -> Mechanics {
        self.get(name)
            .map(|m| m.mechanics)
            .unwrap_or(self.default.mechanics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_present() {
        let m = GamemodeManager::with_defaults();
        assert_eq!(m.names().len(), 4);
        assert_eq!(m.default_mode().name, "survival");
        assert!(m.mechanics("creative").creative);
        assert!(m.mechanics("spectator").spectator);
    }

    #[test]
    fn register_custom() {
        let mut m = GamemodeManager::with_defaults();
        let id = m.register("bedwars", Mechanics::survival());
        assert_eq!(m.names().len(), 5);
        assert!(m.get("bedwars").is_some());
        assert_eq!(m.get("bedwars").map(|g| g.id), Some(id));
    }

    #[test]
    fn unknown_falls_back() {
        let m = GamemodeManager::with_defaults();
        assert_eq!(m.mechanics("nope").pvp, m.default_mode().mechanics.pvp);
    }
}
