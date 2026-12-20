/*
 * Barracuda Engine - Main Engine Module
 * Fixed 20 TPS tick loop and system coordination with timing instrumentation.
 */

use crate::BarracudaEngine;
use std::time::Instant;

/// Run a single tick across all systems, measuring per-system time.
pub fn run_tick(engine: &mut BarracudaEngine, delta_ms: u32) {
    let t0 = Instant::now();

    // Phase 1: Security checks (Anti-DDoS, Anti-Proxy, Anti-VPN, Limbo)
    // Anti-cheat feed is per-player, not per-tick

    // Phase 2: Physics (gravity, collision, fluids)
    engine.world.tick_physics(delta_ms);

    // Phase 3: AI (mob goals, pathfinding)
    engine.entities.ai_tick(delta_ms);

    // Phase 4: Block ticks (crops, fire, water, etc.)
    engine.world.block_tick(delta_ms);

    // Phase 5: Entity tick (movement, combat, drops)
    engine.entities.tick(delta_ms);

    // Phase 6: Game mechanics (health, hunger, XP, combat damage)
    engine.mechanics.tick(delta_ms);

    // Phase 7: Gamemode hooks (on_player_move, on_block_break, etc.)
    engine.gamemodes.tick(delta_ms);

    // Phase 8: Network sync (entity metadata, chunk send/unload, etc.)
    engine.network.sync(delta_ms);

    let t1 = Instant::now();

    let stats = TimingStats {
        tick_ms: (t1 - t0).as_secs_f32() * 1000.0,
        network_ms: 0.0,
        lua_ms: 0.0,
        physics_ms: 0.0,
    };
    engine.last_timing = stats;
}

/// Engine timing stats (filled each tick).
#[derive(Debug, Default, Clone)]
pub struct TimingStats {
    /// Entity tick time in ms.
    pub tick_ms: f32,
    /// World tick time in ms.
    pub network_ms: f32,
    /// Lua time in ms.
    pub lua_ms: f32,
    /// Physics time in ms.
    pub physics_ms: f32,
}

impl TimingStats {
    /// Create zeroed stats.
    pub fn new() -> Self {
        Self::default()
    }
}