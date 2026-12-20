/*
 * Barracuda Engine - Main Engine Module
 * Fixed 20 TPS tick loop and system coordination with timing instrumentation.
 */

use crate::BarracudaEngine;
use std::time::Instant;

/// Run a single tick across all systems, measuring per-system time.
pub fn run_tick(engine: &mut BarracudaEngine, delta_ms: u32) {
    let t0 = Instant::now();
    engine.entities.tick(delta_ms);
    let t1 = Instant::now();
    engine.world.tick(delta_ms);
    let t2 = Instant::now();
    engine.lua.tick(delta_ms);
    let _ = engine.lua.dispatch("tick");
    let t3 = Instant::now();

    let stats = TimingStats {
        tick_ms: (t1 - t0).as_secs_f32() * 1000.0,
        network_ms: (t2 - t1).as_secs_f32() * 1000.0,
        lua_ms: (t3 - t2).as_secs_f32() * 1000.0,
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
