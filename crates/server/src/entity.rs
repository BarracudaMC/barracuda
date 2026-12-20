/*
 * Barracuda Engine - Entity SoA Storage
 * Structure-of-Arrays for cache-friendly entity ticking at scale. Includes
 * AABB collision, gravity, velocity interpolation.
 */

use std::collections::HashMap;
use uuid::Uuid;

/// Entity archetype (defines component layout).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Archetype {
    /// Player.
    Player,
    /// Mob.
    Mob,
    /// Item.
    Item,
    /// Projectile.
    Projectile,
}

/// SoA-aligned player record.
#[derive(Debug, Clone)]
pub struct PlayerData {
    /// Entity id.
    pub id: Uuid,
    /// Display name.
    pub name: String,
    /// Position.
    pub x: f32,
    /// Y.
    pub y: f32,
    /// Z.
    pub z: f32,
    /// Velocity X.
    pub vx: f32,
    /// Velocity Y.
    pub vy: f32,
    /// Velocity Z.
    pub vz: f32,
    /// Health.
    pub health: f32,
    /// On ground.
    pub on_ground: bool,
}

/// Entity registry using SoA layout per archetype.
pub struct EntityRegistry {
    players: HashMap<Uuid, PlayerData>,
    next_id: u64,
}

impl EntityRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self {
            players: HashMap::new(),
            next_id: 1,
        }
    }

    /// Spawn a player at the given position.
    pub fn spawn_player(&mut self, id: Uuid, name: String, x: f32, y: f32, z: f32) {
        self.players.insert(
            id,
            PlayerData {
                id,
                name,
                x,
                y,
                z,
                vx: 0.0,
                vy: 0.0,
                vz: 0.0,
                health: 20.0,
                on_ground: false,
            },
        );
        self.next_id += 1;
    }

    /// Remove a player.
    pub fn remove_player(&mut self, id: Uuid) -> Option<PlayerData> {
        self.players.remove(&id)
    }

    /// Get a player.
    pub fn get_player(&self, id: Uuid) -> Option<&PlayerData> {
        self.players.get(&id)
    }

    /// Mutable player.
    pub fn get_player_mut(&mut self, id: Uuid) -> Option<&mut PlayerData> {
        self.players.get_mut(&id)
    }

    /// Number of players.
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Iterate over players (for load harness / spatial rebuild).
    pub fn players_iter(&self) -> impl Iterator<Item = &PlayerData> {
        self.players.values()
    }

    /// Tick all players: integrate gravity, apply gravity, ground clamp.
    pub fn tick(&mut self, delta_ms: u32) {
        let dt = (delta_ms as f32) / 1000.0;
        let gravity = -32.0f32;
        for p in self.players.values_mut() {
            if !p.on_ground {
                p.vy += gravity * dt;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.z += p.vz * dt;
            if p.y < 0.0 {
                p.y = 0.0;
                p.vy = 0.0;
                p.on_ground = true;
            }
        }
    }

    /// AI tick: per-mob AI logic (stub for now).
    pub fn ai_tick(&mut self, delta_ms: u32) {
        let _ = delta_ms;
        // AI logic handled per-mob via gamemode modules
    }

    /// AABB overlap test between two players (radius 0.3, height 1.8).
    pub fn players_collide(&self, a: Uuid, b: Uuid) -> bool {
        let (pa, pb) = match (self.players.get(&a), self.players.get(&b)) {
            (Some(x), Some(y)) => (x, y),
            _ => return false,
        };
        let r = 0.3f32;
        let h = 1.8f32;
        pa.x - r < pb.x + r
            && pa.x + r > pb.x - r
            && pa.y < pb.y + h
            && pa.y + h > pb.y
            && pa.z - r < pb.z + r
            && pa.z + r > pb.z - r
    }
}

impl Default for EntityRegistry {
    fn default() -> Self {
        Self::new()
    }
}