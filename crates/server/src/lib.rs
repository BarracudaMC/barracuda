//! Barracuda Engine - Rust Layer.
//! All vanilla content as pluggable modules + bundled security suite + gamemode framework.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
#![allow(missing_docs)]
#![warn(unsafe_code)]

use std::fmt::Write;

pub use ffi as ffi_abi;
pub use nbt;
pub use protocol as protocol_crate;
pub use protocol as protocol;
pub use world as world_crate;

// Re-export core modules for backward compatibility with old files.
pub use core::spatial;
pub use core::codec;

// Make external `core` crate accessible as `crate::core` for old files.
pub use core as core;

pub mod math {
    pub use core::math::{AABB, BlockPos, Vec3};
    pub use crate::modules::blocks::block::{Block, Material};
}

pub mod anti_ddos;
pub mod anti_proxy;
pub mod anti_vpn;
pub mod action;
pub mod anticheat;
pub mod auto_moderator;
pub mod combat;
pub mod commands;
pub mod engine;
pub mod entity;
pub mod events;
pub mod ffi;
pub mod gamemode;
pub mod limbo;
pub mod loadtest;
pub mod lua_api;
pub mod lua_runtime;
pub mod mob_ai;
pub mod module;
pub mod network;
pub mod plugin;
pub mod proxy;
pub mod reputation;
pub mod verdict;
pub mod modules;

pub mod blocks {
    pub use crate::modules::blocks::*;
}

pub mod items {
    pub use crate::modules::items::*;
}

pub mod entities {
    pub use crate::modules::entities::*;
}

pub mod ai {
    pub use crate::modules::ai::*;
}

pub mod mechanics {
    pub use crate::modules::mechanics::*;
}

pub use gamemode::Mechanics;

pub mod world {
    pub use crate::modules::world::*;
}

/// Top-level engine handle.
pub struct BarracudaEngine {
    /// Engine configuration.
    pub config: EngineConfig,
    /// Network stack.
    pub network: network::NetworkHandle,
    /// World / tiered storage.
    pub world: world::WorldHandle,
    /// Entity registry.
    pub entities: entity::EntityRegistry,
    /// Event bus.
    pub events: events::EventBus,
    /// LuaJIT actor runtime.
    pub lua: lua_runtime::LuaRuntime<'static>,
    /// Plugin manager.
    pub plugins: plugin::PluginManager,
    /// Module loader (all vanilla content modules).
    pub modules: module::ModuleLoader,
    /// Gamemode manager.
    pub gamemodes: gamemode::GamemodeManager,
    /// Current tick counter.
    pub tick: u64,
    /// Last tick timing stats.
    pub last_timing: engine::TimingStats,
    /// AntiCheat model.
    pub anticheat: anticheat::AcModel,
    /// Intelligent auto-moderator.
    pub moderator: auto_moderator::AutoModerator,
    /// Security: Anti-DDoS enabled.
    pub anti_ddos_enabled: bool,
    /// Security: Anti-Proxy enabled.
    pub anti_proxy_enabled: bool,
    /// Security: Anti-VPN enabled.
    pub anti_vpn_enabled: bool,
    /// Game mechanics.
    pub mechanics: Mechanics,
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
    /// Max cached serialized chunk blobs.
    pub chunk_cache: usize,
    /// Soft entity budget (players + mobs).
    pub entity_budget: usize,
    /// Network: compression threshold in bytes (0 = disabled).
    pub compression_threshold: u32,
    /// Network: coalesce small packets into a single flush.
    pub batch_packets: bool,
    /// Multi-gamemode network.
    pub gamemodes_enabled: bool,
    /// Default gamemode name assigned on join.
    pub gamemode_default: String,
    /// Anti-DDoS enabled.
    pub anti_ddos: bool,
    /// Anti-Proxy enabled.
    pub anti_proxy: bool,
    /// Anti-VPN enabled.
    pub anti_vpn: bool,
    /// Anticheat enabled.
    pub anticheat_enabled: bool,
    /// Proxy enabled.
    pub proxy_enabled: bool,
    /// Limbo enabled.
    pub limbo_enabled: bool,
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
            anti_ddos: true,
            anti_proxy: true,
            anti_vpn: true,
            anticheat_enabled: true,
            proxy_enabled: false,
            limbo_enabled: true,
        }
    }
}

/// Load engine config from a path (simplified: returns defaults if file missing).
pub fn engine_config_from_path(_path: &str) -> EngineConfig {
    EngineConfig::default()
}

impl BarracudaEngine {
    /// Create a new engine.
    pub fn new(config: EngineConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let anti_ddos_enabled = config.anti_ddos;
        let anti_proxy_enabled = config.anti_proxy;
        let anti_vpn_enabled = config.anti_vpn;
        Ok(Self {
            network: network::NetworkHandle::new(&config.bind)?,
            world: world::WorldHandle::new()?,
            entities: entity::EntityRegistry::new(),
            events: events::EventBus::new(),
            lua: lua_runtime::LuaRuntime::new(config.lua_memory_limit_mb)?,
            plugins: plugin::PluginManager::new(),
            modules: module::ModuleLoader::new(),
            gamemodes: gamemode::GamemodeManager::new(),
            config,
            tick: 0,
            last_timing: engine::TimingStats::new(),
            anticheat: anticheat::AcModel::new(".barracuda/ac_patterns.json"),
            moderator: auto_moderator::AutoModerator::new(
                ".barracuda/ac_patterns.json",
                auto_moderator::Config::default(),
            ),
            anti_ddos_enabled,
            anti_proxy_enabled,
            anti_vpn_enabled,
            mechanics: Mechanics::default(),
        })
    }

    /// Start the engine.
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

    /// Stop the engine.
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
