/*
 * Barracuda Engine - Mob AI (FSM, no A-star/Brain)
 * Finite State Machine: idle -> chase -> attack. Straight-line movement toward
 * the nearest player from the spatial grid. Global AI time budget caps work.
 */

#![allow(missing_docs)]

/// Mob AI state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobState {
    /// Idle.
    Idle,
    /// Chasing a target.
    Chase,
    /// Attacking.
    Attack,
}

/// A mob with FSM state.
#[derive(Debug, Clone)]
pub struct Mob {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub state: MobState,
    pub target: Option<u32>,
}

impl Mob {
    /// Create a mob at a position.
    pub fn new(id: u32, x: f32, y: f32, z: f32) -> Self {
        Self {
            id,
            x,
            y,
            z,
            state: MobState::Idle,
            target: None,
        }
    }
}

/// AI time budget controller (max ms per tick).
pub struct AiBudget {
    max_ms: f32,
    used_ms: f32,
}

impl AiBudget {
    /// Create a budget of `max_ms` per tick.
    pub fn new(max_ms: f32) -> Self {
        Self {
            max_ms,
            used_ms: 0.0,
        }
    }

    /// Reset at the start of a tick.
    pub fn reset(&mut self) {
        self.used_ms = 0.0;
    }

    /// Whether there is budget left.
    pub fn has_budget(&self) -> bool {
        self.used_ms < self.max_ms
    }

    /// Consume `ms` of budget.
    pub fn spend(&mut self, ms: f32) {
        self.used_ms += ms;
    }
}

/// Run one FSM step for a mob toward the nearest player (straight line).
/// Returns the new state.
pub fn step(mob: &mut Mob, nearest: Option<(f32, f32, f32)>, dist: f32) -> MobState {
    match nearest {
        Some((px, py, pz)) => {
            let dx = px - mob.x;
            let dz = pz - mob.z;
            let len = (dx * dx + dz * dz).sqrt();
            if len > 1e-4 {
                let speed = 0.05f32; /* blocks per tick */
                mob.x += (dx / len) * speed;
                mob.z += (dz / len) * speed;
                mob.y = py;
            }
            if dist <= 1.5 {
                mob.state = MobState::Attack;
            } else {
                mob.state = MobState::Chase;
            }
            mob.state
        }
        None => {
            mob.state = MobState::Idle;
            mob.state
        }
    }
}

/// Mob spawner + world simulation (mobs, redstone, fluid ticks).
pub struct WorldSim {
    pub mobs: Vec<Mob>,
    next_mob: u32,
    budget: AiBudget,
    redstone: Vec<(i32, i32, i32, u8)>, /* pos + power */
    fluids: Vec<(i32, i32, i32, u8)>,   /* pos + level */
}

impl WorldSim {
    /// Create a sim with the given AI budget (ms/tick).
    pub fn new(ai_budget_ms: f32) -> Self {
        Self {
            mobs: Vec::new(),
            next_mob: 1,
            budget: AiBudget::new(ai_budget_ms),
            redstone: Vec::new(),
            fluids: Vec::new(),
        }
    }

    /// Spawn a mob at a position; returns its id.
    pub fn spawn(&mut self, x: f32, y: f32, z: f32) -> u32 {
        let id = self.next_mob;
        self.next_mob += 1;
        self.mobs.push(Mob::new(id, x, y, z));
        id
    }

    /// Set a redstone source (pos + power).
    pub fn set_redstone(&mut self, x: i32, y: i32, z: i32, power: u8) {
        self.redstone.push((x, y, z, power));
    }

    /// Set a fluid source (pos + level).
    pub fn set_fluid(&mut self, x: i32, y: i32, z: i32, level: u8) {
        self.fluids.push((x, y, z, level));
    }

    /// Tick: run mob FSM within budget, propagate redstone/fluid.
    /// Returns number of mobs processed.
    pub fn tick(&mut self, players: &[(f32, f32, f32)]) -> usize {
        self.budget.reset();
        let mut processed = 0;
        for mob in &mut self.mobs {
            if !self.budget.has_budget() {
                break; /* defer rest to next tick */
            }
            /* find nearest player */
            let mut best: Option<(f32, f32, f32)> = None;
            let mut best_d = f32::INFINITY;
            for p in players {
                let dx = p.0 - mob.x;
                let dz = p.2 - mob.z;
                let d = dx * dx + dz * dz;
                if d < best_d {
                    best_d = d;
                    best = Some(*p);
                }
            }
            let dist = best_d.sqrt();
            step(mob, best, dist);
            self.budget.spend(0.01); /* amortized cost */
            processed += 1;
        }
        /* redstone propagation: power spreads to neighbors (simplified) */
        let n = self.redstone.len();
        for i in 0..n {
            if let Some((x, y, z, p)) = self.redstone.get(i).copied() {
                if p > 1 {
                    self.redstone.push((x + 1, y, z, p - 1));
                    self.redstone.push((x - 1, y, z, p - 1));
                }
            }
        }
        /* fluid spread: level decreases with distance */
        let fn_ = self.fluids.len();
        for i in 0..fn_ {
            if let Some((x, y, z, lvl)) = self.fluids.get(i).copied() {
                if lvl > 1 {
                    self.fluids.push((x, y - 1, z, lvl - 1));
                }
            }
        }
        processed
    }

    /// Natural spawn: spawn mobs in dark areas (light < 8) near players, up to
    /// a cap. Deterministic-ish via a simple hash of position + tick.
    pub fn natural_spawn(
        &mut self,
        light: &[u8],
        size: i32,
        players: &[(f32, f32, f32)],
        cap: usize,
    ) {
        if self.mobs.len() >= cap {
            return;
        }
        for (i, &l) in light.iter().enumerate() {
            if l < 8 && self.mobs.len() < cap {
                let x = (i as i32 % size) as f32;
                let z = ((i as i32 / size) % size) as f32;
                /* only spawn near a player (within 32 blocks) */
                let near = players
                    .iter()
                    .any(|p| (p.0 - x).abs() < 32.0 && (p.2 - z).abs() < 32.0);
                if near {
                    self.spawn(x, 64.0, z);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_and_tick() {
        let mut sim = WorldSim::new(1.5);
        sim.spawn(0.0, 64.0, 0.0);
        sim.spawn(10.0, 64.0, 0.0);
        let players = [(5.0, 64.0, 0.0)];
        let n = sim.tick(&players);
        assert!(n >= 1);
        /* mob should move toward player (x decreased from 10) */
        assert!(sim.mobs[1].x < 10.0);
    }

    #[test]
    fn budget_defers() {
        let mut sim = WorldSim::new(0.0); /* zero budget */
        for i in 0..100 {
            sim.spawn(i as f32, 64.0, 0.0);
        }
        let n = sim.tick(&[]);
        assert_eq!(n, 0); /* no budget -> defer all */
    }
}
