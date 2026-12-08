#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
/*
 * Barracuda Engine - Rust Layer
 * Full network stack, entity SoA, world tiered storage, LuaJIT actor runtime,
 * event bus with hundreds of events, plugin system, and a fixed 20 TPS tick loop.
 */
#![allow(missing_docs)]
#![deny(unsafe_code)]

// Re-export the extracted workspace crates so downstream users (launcher FFI,
// tests, tooling) have a single import surface. `protocol`/`world` are aliased
// because this crate already exposes same-named modules.
pub use ffi as ffi_abi;
pub use nbt;
pub use protocol as protocol_crate;
pub use world as world_crate;

/// C-ABI entry points for the Java launcher (JNA).
pub mod ffi;

/// Lightweight learning anti-cheat (dumb AI).
pub mod anticheat;
/// Intelligent auto-moderator (rule + statistical + learned fusion).
pub mod auto_moderator;
/// Combat: lag-comp ring, ray-AABB, damage batch.
pub mod combat;
/// Commands (Brigadier-like) + chat.
pub mod commands;
/// Tick loop and timing.
pub mod engine;
/// Entity SoA registry.
pub mod entity;
/// Typed event system (hundreds of events).
pub mod events;
/// Multi-gamemode network (one instance, many modes).
pub mod gamemode;
/// Async tokio network (scalable connections).
pub mod net;
/// Inventory binding.
pub mod inventory;
/// Load harness (N-player simulation).
pub mod loadtest;
/// Lua FFI API (player/entity/world/inventory proxies).
pub mod lua_api;
/// LuaJIT actor runtime.
pub mod lua_runtime;
/// Mob FSM AI with time budget.
pub mod mob_ai;
/// Network stack.
pub mod network;
/// Plugin system.
pub mod plugin;
/// Vanilla protocol state machine.
pub mod protocol;
/// Live TCP server (end-to-end protocol).
pub mod server;
/// Spatial grid.
pub mod spatial;
/// World tiered storage.
pub mod world;
/// World generation (terrain + biomes).
pub mod worldgen;

/// Top-level engine handle.
pub struct BarracudaEngine {
    /// Engine configuration.
    pub config: EngineConfig,
    /// Network stack.
    pub network: network::NetworkHandle,
    /// World / tiered storage.
    pub world: world::WorldHandle,
    /// Entity SoA registry.
    pub entities: entity::EntityRegistry,
    /// Event bus (hundreds of events).
    pub events: events::EventBus,
    /// LuaJIT actor runtime.
    pub lua: lua_runtime::LuaRuntime<'static>,
    /// Plugin manager.
    pub plugins: plugin::PluginManager,
    /// Current tick counter.
    pub tick: u64,
    /// Last tick timing stats.
    pub last_timing: engine::TimingStats,
    /// AntiCheat model.
    pub anticheat: anticheat::AcModel,
    /// Intelligent auto-moderator (replaces admins for common cases).
    pub moderator: auto_moderator::AutoModerator,
}

/// Engine configuration.
#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// Bind address.
    pub bind: String,
    /// Max players.
    pub max_players: u32,
    /// MOTD.
    pub motd: String,
    /// Protocol version.
    pub protocol_version: i32,
    /// Worker threads (0 = auto).
    pub worker_threads: usize,
    /// Ticks per second.
    pub tick_rate: u32,
    /// Per-actor Lua memory limit (MB).
    pub lua_memory_limit_mb: u32,
    /// Chunk view distance (chunks).
    pub view_distance: u32,
    /// Max cached serialized chunk blobs (bounds the 2 GB budget).
    pub chunk_cache: usize,
    /// Soft entity budget (players + mobs).
    pub entity_budget: usize,
    /// Network: compression threshold in bytes (0 = disabled). Frames >= this
    /// are zlib-compressed on the wire to cut bandwidth.
    pub compression_threshold: u32,
    /// Network: coalesce small packets into a single flush (lower overhead).
    pub batch_packets: bool,
    /// Multi-gamemode network: one instance hosts many modes with distinct
    /// mechanics (survival, creative, pvp, ...). Toggle in config.
    pub gamemodes_enabled: bool,
    /// Default gamemode name assigned on join when multi-mode is enabled.
    pub gamemode_default: String,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:25565".into(),
            max_players: 5000,
            motd: "Barracuda Server".into(),
            protocol_version: 763,
            worker_threads: 0,
            tick_rate: 20,
            lua_memory_limit_mb: 32,
            view_distance: 10,
            chunk_cache: 4096,
            entity_budget: 8000,
            compression_threshold: 0,
            batch_packets: true,
            gamemodes_enabled: false,
            gamemode_default: "survival".into(),
        }
    }
}

impl EngineConfig {
    /// Tuned profile for 1500 players on ~1.25 vCPU and 2 GB RAM.
    ///
    /// The knobs trade memory for CPU: a smaller view distance and chunk cache
    /// keep the hot set inside RAM, while the entity budget caps the tick cost.
    pub fn profile_1500() -> Self {
        Self {
            max_players: 1500,
            view_distance: 6,
            chunk_cache: 2048,
            entity_budget: 4000,
            lua_memory_limit_mb: 24,
            tick_rate: 20,
            ..Self::default()
        }
    }
}

/// Load an `EngineConfig` from a minimal TOML file, falling back to defaults
/// for any missing/invalid field. Never fails (missing file → defaults).
pub fn engine_config_from_path(path: &str) -> EngineConfig {
    let mut cfg = EngineConfig::default();
    let txt = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return cfg,
    };
    for line in txt.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            let v = v.trim().trim_matches('"');
            match k {
                "bind" => cfg.bind = v.to_string(),
                "max_players" => {
                    if let Ok(n) = v.parse() {
                        cfg.max_players = n;
                    }
                }
                "motd" => cfg.motd = v.to_string(),
                "protocol_version" => {
                    if let Ok(n) = v.parse() {
                        cfg.protocol_version = n;
                    }
                }
                "tick_rate" => {
                    if let Ok(n) = v.parse() {
                        cfg.tick_rate = n;
                    }
                }
                "lua_memory_limit_mb" => {
                    if let Ok(n) = v.parse() {
                        cfg.lua_memory_limit_mb = n;
                    }
                }
                "view_distance" => {
                    if let Ok(n) = v.parse() {
                        cfg.view_distance = n;
                    }
                }
                "chunk_cache" => {
                    if let Ok(n) = v.parse() {
                        cfg.chunk_cache = n;
                    }
                }
                "entity_budget" => {
                    if let Ok(n) = v.parse() {
                        cfg.entity_budget = n;
                    }
                }
                "compression_threshold" => {
                    if let Ok(n) = v.parse() {
                        cfg.compression_threshold = n;
                    }
                }
                "batch_packets" => {
                    cfg.batch_packets = v == "true";
                }
                "gamemodes_enabled" => {
                    cfg.gamemodes_enabled = v == "true";
                }
                "gamemode_default" => {
                    cfg.gamemode_default = v.to_string();
                }
                _ => {}
            }
        }
    }
    cfg
}

impl BarracudaEngine {
    /// Create a new engine.
    pub fn new(config: EngineConfig) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            network: network::NetworkHandle::new(&config.bind)?,
            world: world::WorldHandle::new()?,
            entities: entity::EntityRegistry::new(),
            events: events::EventBus::new(),
            lua: lua_runtime::LuaRuntime::new(config.lua_memory_limit_mb)?,
            plugins: plugin::PluginManager::new(),
            config,
            tick: 0,
            last_timing: engine::TimingStats::new(),
            anticheat: anticheat::AcModel::new(".barracuda/ac_patterns.json"),
            moderator: auto_moderator::AutoModerator::new(
                ".barracuda/ac_patterns.json",
                auto_moderator::Config::default(),
            ),
        })
    }

    /// Start the engine: bind network, start Lua, fire ServerStart.
    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.network.start()?;
        self.lua.start()?;
        self.events.dispatch(&events::EngineEvent::ServerStart {
            motd: self.config.motd.clone(),
            max_players: self.config.max_players,
        });
        tracing::info!("Barracuda engine started on {}", self.config.bind);
        Ok(())
    }

    /// Stop the engine: fire ServerStop, stop network + Lua.
    pub fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.events.dispatch(&events::EngineEvent::ServerStop {
            reason: "shutdown".into(),
        });
        self.network.stop()?;
        self.lua.stop()?;
        tracing::info!("Barracuda engine stopped");
        Ok(())
    }

    /// Run a single tick (20 TPS fixed step).
    pub fn tick(&mut self, delta_ms: u32) {
        self.tick += 1;
        engine::run_tick(self, delta_ms);
        self.events.dispatch(&events::EngineEvent::ServerTick {
            delta_ms,
            tps: 20.0,
        });
    }
}
