/*
 * Barracuda Engine - Combat
 * Lag-compensated ring buffer (20 ticks of player positions), SIMD ray-AABB
 * (slab) hit test, and combined damage/knockback packet batching.
 */

#![allow(missing_docs)]

/// A position snapshot for lag compensation.
#[derive(Debug, Clone, Copy)]
pub struct Snapshot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub tick: u64,
}

/// Lag-compensated ring buffer (20 ticks of history).
pub struct LagCompRing {
    buf: Vec<Snapshot>,
    head: usize,
    count: usize,
}

impl LagCompRing {
    /// Create a ring holding `cap` snapshots (default 20).
    pub fn new(cap: usize) -> Self {
        Self {
            buf: vec![
                Snapshot {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                    tick: 0
                };
                cap.max(1)
            ],
            head: 0,
            count: 0,
        }
    }

    /// Push a snapshot.
    pub fn push(&mut self, s: Snapshot) {
        if let Some(slot) = self.buf.get_mut(self.head) {
            *slot = s;
        }
        self.head = (self.head + 1) % self.buf.len();
        if self.count < self.buf.len() {
            self.count += 1;
        }
    }

    /// Get the snapshot closest to `target_tick` (linear scan, small N).
    pub fn get_at(&self, target_tick: u64) -> Option<Snapshot> {
        if self.count == 0 {
            return None;
        }
        let mut best: Option<Snapshot> = None;
        let mut best_d = u64::MAX;
        for i in 0..self.count {
            let idx = (self.head + self.buf.len() - 1 - i) % self.buf.len();
            let s = self.buf.get(idx).copied()?;
            let d = s.tick.abs_diff(target_tick);
            if d < best_d {
                best_d = d;
                best = Some(s);
            }
        }
        best
    }
}

/// Ray-AABB intersection (slab method). Returns true if the ray hits the box.
pub fn ray_aabb(
    ox: f32,
    oy: f32,
    oz: f32,
    dx: f32,
    dy: f32,
    dz: f32,
    minx: f32,
    miny: f32,
    minz: f32,
    maxx: f32,
    maxy: f32,
    maxz: f32,
) -> bool {
    let mut tmin = 0.0f32;
    let mut tmax = f32::INFINITY;
    let axes = [
        (ox, dx, minx, maxx),
        (oy, dy, miny, maxy),
        (oz, dz, minz, maxz),
    ];
    for (o, d, mn, mx) in axes {
        if d.abs() < 1e-8 {
            if o < mn || o > mx {
                return false;
            }
        } else {
            let mut t1 = (mn - o) / d;
            let mut t2 = (mx - o) / d;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    true
}

/// A combined damage + knockback packet batch (one buffer per tick).
pub struct DamageBatch {
    pub buf: Vec<u8>,
}

impl DamageBatch {
    /// Create a batch with the given capacity.
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    /// Append a damage+knockback record (entity_id, damage, vx, vy, vz).
    pub fn push(&mut self, entity_id: u32, damage: f32, vx: f32, vy: f32, vz: f32) {
        self.buf.extend_from_slice(&entity_id.to_le_bytes());
        self.buf.extend_from_slice(&damage.to_le_bytes());
        self.buf.extend_from_slice(&vx.to_le_bytes());
        self.buf.extend_from_slice(&vy.to_le_bytes());
        self.buf.extend_from_slice(&vz.to_le_bytes());
    }

    /// Number of records in the batch.
    pub fn len(&self) -> usize {
        self.buf.len() / 20
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_hits_box() {
        assert!(ray_aabb(
            0.0, 0.5, 0.5, 1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 4.0, 1.0, 1.0
        ));
    }

    #[test]
    fn ring_get_at() {
        let mut r = LagCompRing::new(20);
        r.push(Snapshot {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            tick: 5,
        });
        let s = r.get_at(5).unwrap();
        assert_eq!(s.tick, 5);
    }
}
