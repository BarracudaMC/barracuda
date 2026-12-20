/*
 * Barracuda Engine - Lua FFI API
 * Registers the `barracuda` global with real player/entity/world/inventory
 * proxies backed by shared engine state (Arc<Mutex<SharedCtx>>). Each proxy is
 * a Lua table of closures that lock the shared context and operate on ids.
 */

#![allow(missing_docs)]

use crate::gamemode::{Gamemode, GamemodeManager, Mechanics};
use mlua::{Lua, Table};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Shared engine state exposed to Lua (behind a mutex).
pub struct SharedCtx {
    pub players: HashMap<u32, PlayerNet>,
    pub entities: HashMap<u32, EntityNet>,
    pub blocks: HashMap<(i32, i32, i32), u16>,
    pub next_player: u32,
    pub next_entity: u32,
    pub log: Vec<String>,
    /// Custom gamemodes registered by `.luamc` scripts (bedwars, guilds, ...).
    pub gamemodes: GamemodeManager,
}

pub struct PlayerNet {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub health: f32,
    pub gamemode: u32,
}

pub struct EntityNet {
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl SharedCtx {
    pub fn new() -> Self {
        Self {
            players: HashMap::new(),
            entities: HashMap::new(),
            blocks: HashMap::new(),
            next_player: 1,
            next_entity: 1,
            log: Vec::new(),
            gamemodes: GamemodeManager::with_defaults(),
        }
    }

    pub fn spawn_player(&mut self, name: &str) -> u32 {
        let id = self.next_player;
        self.next_player += 1;
        self.players.insert(
            id,
            PlayerNet {
                name: name.to_string(),
                x: 0.0,
                y: 64.0,
                z: 0.0,
                health: 20.0,
                gamemode: 0,
            },
        );
        id
    }
}

pub type Shared = Arc<Mutex<SharedCtx>>;

fn vec3_table<'lua>(lua: &'lua Lua, x: f32, y: f32, z: f32) -> mlua::Result<Table<'lua>> {
    let t = lua.create_table()?;
    t.set("x", x)?;
    t.set("y", y)?;
    t.set("z", z)?;
    Ok(t)
}

/// Register the `barracuda` global into a Lua state.
pub fn register<'lua>(lua: &'lua Lua, shared: &Shared) -> mlua::Result<()> {
    let g = lua.globals();
    let b = lua.create_table()?;
    let s = shared.clone();

    // barracuda.log(level, msg)
    let s_log = shared.clone();
    b.set(
        "log",
        lua.create_function(move |_, (level, msg): (String, String)| {
            s_log
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .log
                .push(format!("[{}] {}", level, msg));
            Ok(())
        })?,
    )?;

    // barracuda.spawn_player(name) -> id
    b.set(
        "spawn_player",
        lua.create_function(move |_, name: String| {
            let id = s
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .spawn_player(&name);
            Ok(id)
        })?,
    )?;

    // barracuda.register_gamemode(name, {pvp=,pve=,creative=,keep_inventory=,
    //   hunger=,flight=,spectator=}) -> id
    // Define custom modes (bedwars, guilds, ...) from .luamc; we ship only
    // survival/creative/adventure/spectator.
    let s_gm = shared.clone();
    b.set(
        "register_gamemode",
        lua.create_function(move |_, (name, opts): (String, Table)| {
            let get = |k: &str, d: bool| opts.get::<_, bool>(k).unwrap_or(d);
            let gm = Gamemode {
                id: name.clone(),
                name,
                modules: Vec::new(),
                mechanics: Mechanics {
                    pvp: get("pvp", true),
                    pve: get("pve", true),
                    creative: get("creative", false),
                    keep_inventory: get("keep_inventory", false),
                    hunger: get("hunger", true),
                    flight: get("flight", false),
                    spectator: get("spectator", false),
                    build: get("build", true),
                    break_blocks: get("break_blocks", true),
                    place_blocks: get("place_blocks", true),
                    mob_spawning: get("mob_spawning", true),
                    natural_regeneration: get("natural_regeneration", true),
                },
            };
            let id = s_gm
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .gamemodes
                .register(gm);
            Ok(id)
        })?,
    )?;

    // barracuda.gamemodes() -> { "survival", "creative", ... }
    let s_gm2 = shared.clone();
    b.set(
        "gamemodes",
        lua.create_function(move |lua, ()| {
            let guard = s_gm2
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let names: Vec<String> = guard
                .gamemodes
                .names()
                .into_iter()
                .map(String::from)
                .collect();
            drop(guard);
            let t = lua.create_table()?;
            for n in names {
                t.push(n)?;
            }
            Ok(t)
        })?,
    )?;

    // barracuda.player(id) -> proxy table
    let s_pl = shared.clone();
    b.set(
        "player",
        lua.create_function(move |lua, id: u32| {
            let t = lua.create_table()?;
            let s1 = s_pl.clone();
            t.set(
                "name",
                lua.create_function(move |_, ()| {
                    let c = s1.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    Ok(c.players
                        .get(&id)
                        .map(|p| p.name.clone())
                        .unwrap_or_default())
                })?,
            )?;
            let s2 = s_pl.clone();
            t.set(
                "position",
                lua.create_function(move |lua, ()| {
                    let c = s2.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if let Some(p) = c.players.get(&id) {
                        vec3_table(lua, p.x, p.y, p.z)
                    } else {
                        vec3_table(lua, 0.0, 0.0, 0.0)
                    }
                })?,
            )?;
            let s3 = s_pl.clone();
            t.set(
                "teleport",
                lua.create_function(move |_, (x, y, z): (f32, f32, f32)| {
                    let mut c = s3.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if let Some(p) = c.players.get_mut(&id) {
                        p.x = x;
                        p.y = y;
                        p.z = z;
                    }
                    Ok(())
                })?,
            )?;
            let s4 = s_pl.clone();
            t.set(
                "health",
                lua.create_function(move |_, ()| {
                    let c = s4.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    Ok(c.players.get(&id).map(|p| p.health).unwrap_or(0.0))
                })?,
            )?;
            let s5 = s_pl.clone();
            t.set(
                "set_health",
                lua.create_function(move |_, hp: f32| {
                    let mut c = s5.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if let Some(p) = c.players.get_mut(&id) {
                        p.health = hp;
                    }
                    Ok(())
                })?,
            )?;
            let s6 = s_pl.clone();
            t.set(
                "gamemode",
                lua.create_function(move |_, ()| {
                    let c = s6.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    Ok(c.players.get(&id).map(|p| p.gamemode).unwrap_or(0))
                })?,
            )?;
            let s7 = s_pl.clone();
            t.set(
                "set_gamemode",
                lua.create_function(move |_, gm: u32| {
                    let mut c = s7.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if let Some(p) = c.players.get_mut(&id) {
                        p.gamemode = gm;
                    }
                    Ok(())
                })?,
            )?;
            let s8 = s_pl.clone();
            t.set(
                "send_message",
                lua.create_function(move |_, args: mlua::MultiValue| {
                    let msg = args
                        .iter()
                        .find_map(|v| match v {
                            mlua::Value::String(s) => s.to_str().ok(),
                            _ => None,
                        })
                        .unwrap_or("")
                        .to_string();
                    s8.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .log
                        .push(format!("->player{}: {}", id, msg));
                    Ok(())
                })?,
            )?;
            // say = alias for send_message (beginner-friendly)
            let s8b = s_pl.clone();
            t.set(
                "say",
                lua.create_function(move |_, args: mlua::MultiValue| {
                    let msg = args
                        .iter()
                        .find_map(|v| match v {
                            mlua::Value::String(s) => s.to_str().ok(),
                            _ => None,
                        })
                        .unwrap_or("")
                        .to_string();
                    s8b.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .log
                        .push(format!("->player{}: {}", id, msg));
                    Ok(())
                })?,
            )?;
            Ok(t)
        })?,
    )?;

    // barracuda.entity(id) -> proxy
    let s_en = shared.clone();
    b.set(
        "entity",
        lua.create_function(move |lua, id: u32| {
            let t = lua.create_table()?;
            let s1 = s_en.clone();
            t.set(
                "kind",
                lua.create_function(move |_, ()| {
                    let c = s1.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    Ok(c.entities
                        .get(&id)
                        .map(|e| e.kind.clone())
                        .unwrap_or_default())
                })?,
            )?;
            let s2 = s_en.clone();
            t.set(
                "position",
                lua.create_function(move |lua, ()| {
                    let c = s2.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    if let Some(e) = c.entities.get(&id) {
                        vec3_table(lua, e.x, e.y, e.z)
                    } else {
                        vec3_table(lua, 0.0, 0.0, 0.0)
                    }
                })?,
            )?;
            let s3 = s_en.clone();
            t.set(
                "remove",
                lua.create_function(move |_, ()| {
                    s3.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .entities
                        .remove(&id);
                    Ok(())
                })?,
            )?;
            Ok(t)
        })?,
    )?;

    // barracuda.world(name) -> proxy
    let s_w = shared.clone();
    b.set(
        "world",
        lua.create_function(move |lua, _name: String| {
            let t = lua.create_table()?;
            let s1 = s_w.clone();
            t.set(
                "get_block",
                lua.create_function(move |_, (x, y, z): (i32, i32, i32)| {
                    let c = s1.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    Ok(c.blocks.get(&(x, y, z)).copied().unwrap_or(0))
                })?,
            )?;
            let s2 = s_w.clone();
            t.set(
                "set_block",
                lua.create_function(move |_, (x, y, z, id): (i32, i32, i32, u16)| {
                    s2.lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .blocks
                        .insert((x, y, z), id);
                    Ok(())
                })?,
            )?;
            let s3 = s_w.clone();
            t.set(
                "spawn_entity",
                lua.create_function(move |_, kind: String| {
                    let mut c = s3.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                    let id = c.next_entity;
                    c.next_entity += 1;
                    c.entities.insert(
                        id,
                        EntityNet {
                            kind,
                            x: 0.0,
                            y: 64.0,
                            z: 0.0,
                        },
                    );
                    Ok(id)
                })?,
            )?;
            Ok(t)
        })?,
    )?;

    // barracuda.item(id, opts) -> item table
    b.set(
        "item",
        lua.create_function(move |lua, (id, opts): (String, Option<Table>)| {
            let t = lua.create_table()?;
            t.set("id", id)?;
            let count = opts
                .as_ref()
                .and_then(|o| o.get::<_, u32>("count").ok())
                .unwrap_or(1);
            t.set("count", count)?;
            Ok(t)
        })?,
    )?;

    // barracuda.on(event, fn) -> defines on_<event> global (dispatch picks it up)
    let s_on = shared.clone();
    b.set(
        "on",
        lua.create_function(move |lua, (name, f): (String, mlua::Function)| {
            let g = lua.globals();
            let key = format!("on_{}", name);
            g.set(key, f)?;
            let _ = s_on.clone();
            Ok(())
        })?,
    )?;

    // barracuda.emit(name, data) -> call on_<name>(data) if defined
    b.set(
        "emit",
        lua.create_function(move |lua, (name, data): (String, mlua::Value)| {
            let key = format!("on_{}", name);
            if let Ok(f) = lua.globals().get::<_, mlua::Function>(key.as_str()) {
                let _ = f.call::<_, mlua::Value>(data);
            }
            Ok(())
        })?,
    )?;

    g.set("barracuda", b.clone())?;
    // Alias Barracuda (capital) for beginner scripts.
    g.set("Barracuda", b)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_api_player_roundtrip() {
        let lua = Lua::new();
        let shared: Shared = Arc::new(Mutex::new(SharedCtx::new()));
        register(&lua, &shared).unwrap();
        let id = shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .spawn_player("Steve");
        assert_eq!(id, 1);
        let f: mlua::Function = lua
            .globals()
            .get::<_, mlua::Table>("barracuda")
            .unwrap()
            .get("player")
            .unwrap();
        let proxy: Table = f.call(id).unwrap();
        let health_fn: mlua::Function = proxy.get("health").unwrap();
        let hp: f32 = health_fn.call(()).unwrap();
        assert_eq!(hp, 20.0);
        let set_hp: mlua::Function = proxy.get("set_health").unwrap();
        set_hp.call::<f32, ()>(5.0f32).unwrap();
        assert_eq!(
            shared
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .players
                .get(&id)
                .unwrap()
                .health,
            5.0
        );
    }
}
