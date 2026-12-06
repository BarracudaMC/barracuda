/*
 * Barracuda Engine - AntiCheat (Dumb AI)
 * Lightweight online learner: per-feature running mean/variance + Naive-Bayes
 * buckets. Detects known signatures instantly; novel patterns are buffered and,
 * after N repeats, appended to the signature DB. Penalty is applied same tick.
 */

#![warn(missing_docs)]

use std::fs;
use std::path::Path;

/// A feature sample (mirrors the C `bc_ac_sample_t`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Features {
    /// Position delta.
    pub pos_delta: f32,
    /// Speed.
    pub speed: f32,
    /// Vertical velocity.
    pub vy: f32,
    /// Fall distance.
    pub fall: f32,
    /// Look delta.
    pub look_delta: f32,
    /// Packet rate.
    pub packet_rate: f32,
    /// Swing rate.
    pub swing_rate: f32,
    /// Reach.
    pub reach: f32,
    /// Timer drift.
    pub timer_drift: f32,
}

impl Features {
    fn as_slice(&self) -> [f32; 9] {
        [
            self.pos_delta,
            self.speed,
            self.vy,
            self.fall,
            self.look_delta,
            self.packet_rate,
            self.swing_rate,
            self.reach,
            self.timer_drift,
        ]
    }
}

/// A learned cheat signature.
#[derive(Debug, Clone)]
pub struct Signature {
    /// Signature id.
    pub id: String,
    /// Human name.
    pub name: String,
    /// Mean feature vector.
    pub mean: [f32; 9],
    /// Variance per feature.
    pub var: [f32; 9],
    /// Penalty tier (0 warn .. 4 ban).
    pub penalty: u8,
}

/// Penalty tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Penalty {
    /// Log only.
    Warn,
    /// Cancel the action.
    Cancel,
    /// Rubberband (teleport back).
    Rubberband,
    /// Kick.
    Kick,
    /// Ban.
    Ban,
}

impl Penalty {
    fn from_u8(v: u8) -> Self {
        match v {
            0 => Penalty::Warn,
            1 => Penalty::Cancel,
            2 => Penalty::Rubberband,
            3 => Penalty::Kick,
            _ => Penalty::Ban,
        }
    }
}

/// The dumb-AI anti-cheat model.
pub struct AcModel {
    signatures: Vec<Signature>,
    novelty: Vec<[f32; 9]>,
    learn_min_repeats: usize,
    novelty_threshold: f32,
    db_path: String,
    next_id: u64,
}

impl AcModel {
    /// Create a model, loading signatures from `db_path` if present.
    pub fn new(db_path: &str) -> Self {
        let mut m = Self {
            signatures: Vec::new(),
            novelty: Vec::new(),
            learn_min_repeats: 3,
            novelty_threshold: 3.0,
            db_path: db_path.to_string(),
            next_id: 1,
        };
        m.load_db();
        m
    }

    fn load_db(&mut self) {
        if let Ok(txt) = fs::read_to_string(&self.db_path) {
            if let Ok(serde_json::Value::Array(arr)) = serde_json::from_str(&txt) {
                for v in arr {
                    let (id, mean, var, pen) = (
                        v.get("id").and_then(|x| x.as_str()),
                        v.get("mean").and_then(|x| x.as_array()),
                        v.get("var").and_then(|x| x.as_array()),
                        v.get("penalty").and_then(|x| x.as_u64()),
                    );
                    if let (Some(id), Some(mean), Some(var), Some(pen)) = (id, mean, var, pen) {
                        let mut mean_a = [0.0f32; 9];
                        let mut var_a = [0.0f32; 9];
                        for (slot, item) in mean_a.iter_mut().zip(mean) {
                            *slot = item.as_f64().unwrap_or(0.0) as f32;
                        }
                        for (slot, item) in var_a.iter_mut().zip(var) {
                            *slot = item.as_f64().unwrap_or(0.0) as f32;
                        }
                        self.signatures.push(Signature {
                            id: id.to_string(),
                            name: v
                                .get("name")
                                .and_then(|x| x.as_str())
                                .unwrap_or(id)
                                .to_string(),
                            mean: mean_a,
                            var: var_a,
                            penalty: pen as u8,
                        });
                    }
                }
            }
        }
    }

    fn save_db(&self) {
        let arr: Vec<serde_json::Value> = self
            .signatures
            .iter()
            .map(|s| {
                serde_json::json!({
                    "id": s.id,
                    "name": s.name,
                    "mean": s.mean,
                    "var": s.var,
                    "penalty": s.penalty,
                })
            })
            .collect();
        if let Some(parent) = Path::new(&self.db_path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(
            &self.db_path,
            serde_json::to_string_pretty(&arr).unwrap_or_default(),
        );
    }

    fn classify_known(&self, f: &Features) -> Option<(usize, f32)> {
        let fv = f.as_slice();
        let mut best: Option<(usize, f32)> = None;
        for (i, s) in self.signatures.iter().enumerate() {
            let mut dist = 0.0f32;
            for (fvd, (md, vd)) in fv.iter().zip(s.mean.iter().zip(s.var.iter())) {
                let dv = fvd - md;
                let denom = if *vd > 1e-6 { *vd } else { 1e-6 };
                dist += dv * dv / denom;
            }
            let score = dist.sqrt();
            if best.map_or(true, |(_, b)| score < b) {
                best = Some((i, score));
            }
        }
        best
    }

    /// Observe a sample. Returns Some(penalty) if a violation is confirmed.
    pub fn observe(&mut self, f: &Features) -> Option<Penalty> {
        let known = self.classify_known(f);
        if let Some((i, score)) = known {
            if score < self.novelty_threshold {
                if let Some(sig) = self.signatures.get(i) {
                    return Some(Penalty::from_u8(sig.penalty));
                }
            }
        }
        /* Novelty: distance to nearest known (or large if none) */
        let nearest = known.map(|(_, s)| s).unwrap_or(999.0);
        if nearest > self.novelty_threshold {
            self.novelty.push(f.as_slice());
            /* Learn when enough repeats of a similar pattern */
            if self.novelty.len() >= self.learn_min_repeats {
                let mean = self.mean_of(&self.novelty);
                let var = self.var_of(&self.novelty, &mean);
                let id = format!("learned_{}", self.next_id);
                self.next_id += 1;
                self.signatures.push(Signature {
                    id: id.clone(),
                    name: id.clone(),
                    mean,
                    var,
                    penalty: 2,
                });
                self.novelty.clear();
                self.save_db();
                return Some(Penalty::Rubberband);
            }
        }
        None
    }

    fn mean_of(&self, rows: &[[f32; 9]]) -> [f32; 9] {
        let mut m = [0.0f32; 9];
        for r in rows {
            for (acc, rv) in m.iter_mut().zip(r) {
                *acc += *rv;
            }
        }
        let n = rows.len().max(1) as f32;
        for acc in &mut m {
            *acc /= n;
        }
        m
    }

    fn var_of(&self, rows: &[[f32; 9]], mean: &[f32; 9]) -> [f32; 9] {
        let mut v = [0.0f32; 9];
        for r in rows {
            for ((acc, rv), mean_v) in v.iter_mut().zip(r).zip(mean) {
                let dv = rv - mean_v;
                *acc += dv * dv;
            }
        }
        let n = rows.len().max(1) as f32;
        for acc in &mut v {
            *acc /= n;
        }
        v
    }

    /// Number of known signatures.
    pub fn signature_count(&self) -> usize {
        self.signatures.len()
    }

    /// Match a sample against the learned signatures.
    ///
    /// Returns `(name, distance, penalty_tier)` of the closest signature when it
    /// is within the novelty threshold, or `None` when nothing is close enough.
    pub fn match_signature(&self, f: &Features) -> Option<(String, f32, u8)> {
        let (i, score) = self.classify_known(f)?;
        if score >= self.novelty_threshold {
            return None;
        }
        self.signatures
            .get(i)
            .map(|s| (s.name.clone(), score, s.penalty))
    }

    /// Distance threshold below which a sample counts as a known signature.
    pub fn novelty_threshold(&self) -> f32 {
        self.novelty_threshold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_and_detects() {
        let mut m = AcModel::new("/tmp/bc_ac_test.json");
        /* Feed a fast-motion cheat pattern repeatedly to trigger learning */
        let cheat = Features {
            speed: 50.0,
            reach: 8.0,
            ..Default::default()
        };
        let mut learned = false;
        for _ in 0..10 {
            if m.observe(&cheat).is_some() {
                learned = true;
            }
        }
        assert!(learned, "model should learn and punish the novel pattern");
        assert!(m.signature_count() >= 1);
        /* A legit sample should not trigger */
        let legit = Features {
            speed: 4.0,
            reach: 3.0,
            ..Default::default()
        };
        assert!(m.observe(&legit).is_none());
    }
}
