/*
 * Barracuda Engine - Intelligent Auto-Moderator
 *
 * A self-contained moderation brain that replaces human admins for the common
 * cases. It fuses three independent signals into a single, explainable risk
 * score per player:
 *
 *   1. Hard rules      - physical impossibilities (reach, speed, timer, …).
 *   2. Statistical     - robust z-scores against a live global baseline.
 *   3. Learned         - the online Naive-Bayes signatures from `anticheat`.
 *
 * The fused score is smoothed per player (EWMA) and mapped to a tiered action
 * (Allow → Warn → Cancel → Rubberband → Kick → Ban). Every decision carries
 * human-readable reasons and an audit trail, and risk decays over time so a
 * clean player is automatically cleared (a built-in appeal path).
 *
 * The model is total: malformed or extreme samples never panic, they just
 * produce a bounded score.
 */

#![warn(missing_docs)]

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::anticheat::{AcModel, Features, Penalty};

/// A single rule/anomaly/signature hit with a severity weight in `[0,1]`.
#[derive(Debug, Clone)]
pub struct Violation {
    /// Stable reason code (e.g. `reach`, `timer`, `signature:aim`).
    pub code: String,
    /// Human explanation.
    pub detail: String,
    /// Severity weight in `[0,1]`.
    pub weight: f32,
}

/// The action the moderator wants the engine to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Do nothing.
    Allow,
    /// Log a warning to the player.
    Warn,
    /// Cancel the offending action.
    Cancel,
    /// Rubberband the player back.
    Rubberband,
    /// Kick the player.
    Kick,
    /// Ban the player.
    Ban,
}

impl Action {
    fn rank(self) -> u8 {
        match self {
            Action::Allow => 0,
            Action::Warn => 1,
            Action::Cancel => 2,
            Action::Rubberband => 3,
            Action::Kick => 4,
            Action::Ban => 5,
        }
    }
}

/// The full, explainable decision for one observation.
#[derive(Debug, Clone)]
pub struct Decision {
    /// Chosen action.
    pub action: Action,
    /// Fused risk in `[0,1]`.
    pub risk: f32,
    /// Reason codes that fired.
    pub reasons: Vec<String>,
    /// Detailed evidence.
    pub evidence: Vec<Violation>,
}

/// Tunables for the moderator.
#[derive(Debug, Clone)]
pub struct Config {
    /// Per-tick risk retention (0..1). Lower = faster decay / faster forgiveness.
    pub decay: f32,
    /// Risk below this is always allowed.
    pub allow_below: f32,
    /// Risk above this is always a ban.
    pub ban_above: f32,
    /// Clean ticks before a strike is forgiven.
    pub clean_to_forgive: u32,
    /// Audit log path (JSONL). Empty disables auditing.
    pub audit_path: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            decay: 0.82,
            allow_below: 0.3,
            ban_above: 0.92,
            clean_to_forgive: 200,
            audit_path: ".barracuda/audit.jsonl".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
struct Profile {
    ewma: [f32; 9],
    samples: u32,
    risk: f32,
    strikes: u32,
    clean_ticks: u32,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            ewma: [0.0; 9],
            samples: 0,
            risk: 0.0,
            strikes: 0,
            clean_ticks: 0,
        }
    }
}

/// The intelligent moderator.
pub struct AutoModerator {
    model: AcModel,
    players: HashMap<String, Profile>,
    gmean: [f32; 9],
    gvar: [f32; 9],
    gsamples: u64,
    cfg: Config,
}

const EPS: f32 = 1e-6;

impl AutoModerator {
    /// Create a moderator, loading learned signatures from `db_path`.
    pub fn new(db_path: &str, cfg: Config) -> Self {
        Self {
            model: AcModel::new(db_path),
            players: HashMap::new(),
            gmean: [0.0; 9],
            gvar: [0.0; 9],
            gsamples: 0,
            cfg,
        }
    }

    /// Observe one player sample and return an explainable decision.
    pub fn observe(&mut self, player: &str, f: &Features) -> Decision {
        let sample = to_array(f);

        let mut evidence: Vec<Violation> = Vec::new();
        self.hard_rules(f, &mut evidence);
        self.anomalies(&sample, &mut evidence);
        self.signature_hits(f, &mut evidence);

        let instant = fuse(&evidence);
        let action = {
            let profile = self.players.entry(player.to_string()).or_default();
            profile.ewma = blend(&profile.ewma, &sample, 0.25);
            profile.samples = profile.samples.saturating_add(1);
            profile.risk = ((profile.risk * self.cfg.decay) + instant).clamp(0.0, 1.0);
            decide(profile.risk, profile.strikes, &self.cfg)
        };
        if action == Action::Allow {
            // Only clean samples feed the baseline, so a cheater cannot poison it.
            self.update_global(&sample);
        }
        if let Some(profile) = self.players.get_mut(player) {
            if action == Action::Allow {
                profile.clean_ticks = profile.clean_ticks.saturating_add(1);
                if profile.clean_ticks >= self.cfg.clean_to_forgive && profile.strikes > 0 {
                    profile.strikes -= 1;
                    profile.clean_ticks = 0;
                }
            } else {
                profile.clean_ticks = 0;
                if action.rank() >= Action::Kick.rank() {
                    profile.strikes = profile.strikes.saturating_add(1);
                }
            }
        }
        let risk = self
            .players
            .get(player)
            .map(|p| p.risk.clamp(0.0, 1.0))
            .unwrap_or(0.0);

        let reasons = evidence.iter().map(|v| v.code.clone()).collect();
        let decision = Decision {
            action,
            risk,
            reasons,
            evidence,
        };
        self.audit(player, &decision);
        decision
    }

    fn update_global(&mut self, s: &[f32; 9]) {
        self.gsamples = self.gsamples.saturating_add(1);
        let n = self.gsamples as f32;
        for ((mean, var), v) in self
            .gmean
            .iter_mut()
            .zip(self.gvar.iter_mut())
            .zip(s.iter())
        {
            let delta = v - *mean;
            *mean += delta / n;
            *var += delta * (v - *mean);
        }
    }

    fn hard_rules(&self, f: &Features, out: &mut Vec<Violation>) {
        push_if(
            out,
            f.reach > 4.2,
            "reach",
            "reach exceeds vanilla limit",
            0.6,
        );
        push_if(
            out,
            f.speed > 7.5,
            "speed",
            "horizontal speed too high",
            0.5,
        );
        push_if(
            out,
            f.vy < -1.5 && f.fall > 3.5,
            "flight",
            "sustained fall without ground contact",
            0.5,
        );
        push_if(
            out,
            f.timer_drift.abs() > 0.12,
            "timer",
            "movement timer drift",
            0.6,
        );
        push_if(
            out,
            f.packet_rate > 45.0,
            "packet_rate",
            "packet rate above human limit",
            0.4,
        );
        push_if(
            out,
            f.swing_rate > 12.0,
            "nuker",
            "swing rate too high",
            0.3,
        );
        push_if(out, f.look_delta > 3.0, "aim", "look delta too large", 0.3);
    }

    fn anomalies(&self, s: &[f32; 9], out: &mut Vec<Violation>) {
        if self.gsamples < 50 {
            return;
        }
        let pairs = s
            .iter()
            .enumerate()
            .zip(self.gmean.iter().zip(self.gvar.iter()));
        for ((i, v), (mean, var)) in pairs {
            let std = var.max(0.0).sqrt();
            let denom = std + EPS;
            let z = (v - mean).abs() / denom;
            if z > 4.0 {
                let w = (0.2 + (z - 4.0) * 0.05).min(0.5);
                out.push(Violation {
                    code: format!("anomaly:{i}"),
                    detail: format!("feature {i} is {z:.1}σ from baseline"),
                    weight: w,
                });
            }
        }
    }

    fn signature_hits(&self, f: &Features, out: &mut Vec<Violation>) {
        if let Some((name, score, tier)) = self.model.match_signature(f) {
            let base = f32::from(tier) * 0.18 + 0.25;
            let w = (base + (self.model.novelty_threshold() - score) * 0.1).clamp(0.2, 0.95);
            out.push(Violation {
                code: format!("signature:{name}"),
                detail: format!("matches learned signature (distance {score:.2})"),
                weight: w,
            });
        }
    }

    fn audit(&self, player: &str, d: &Decision) {
        if self.cfg.audit_path.is_empty() {
            return;
        }
        let line = serde_json::json!({
            "player": player,
            "action": format!("{:?}", d.action),
            "risk": d.risk,
            "reasons": d.reasons,
        });
        if let Some(parent) = Path::new(&self.cfg.audit_path).parent() {
            let _ = fs::create_dir_all(parent);
        }
        use std::io::Write;
        if let Ok(mut file) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.cfg.audit_path)
        {
            let _ = writeln!(file, "{line}");
        }
    }

    /// Number of players currently tracked.
    pub fn tracked_players(&self) -> usize {
        self.players.len()
    }
}

fn to_array(f: &Features) -> [f32; 9] {
    [
        f.pos_delta,
        f.speed,
        f.vy,
        f.fall,
        f.look_delta,
        f.packet_rate,
        f.swing_rate,
        f.reach,
        f.timer_drift,
    ]
}

fn blend(a: &[f32; 9], b: &[f32; 9], t: f32) -> [f32; 9] {
    let mut out = [0.0; 9];
    for (slot, (av, bv)) in out.iter_mut().zip(a.iter().zip(b.iter())) {
        *slot = av + (bv - av) * t;
    }
    out
}

fn fuse(evidence: &[Violation]) -> f32 {
    let mut sum = 0.0;
    for v in evidence {
        sum += v.weight.clamp(0.0, 1.0);
    }
    // Diminishing returns so many weak signals cannot instantly max out.
    let n = evidence.len().max(1) as f32;
    (sum / (1.0 + (n - 1.0) * 0.35)).clamp(0.0, 1.0)
}

fn decide(risk: f32, strikes: u32, cfg: &Config) -> Action {
    if risk < cfg.allow_below {
        Action::Allow
    } else if risk < 0.5 {
        Action::Warn
    } else if risk < 0.66 {
        Action::Cancel
    } else if risk < 0.8 {
        Action::Rubberband
    } else if risk < cfg.ban_above {
        if strikes >= 2 {
            Action::Ban
        } else {
            Action::Kick
        }
    } else {
        Action::Ban
    }
}

fn push_if(out: &mut Vec<Violation>, cond: bool, code: &str, detail: &str, w: f32) {
    if cond {
        out.push(Violation {
            code: code.to_string(),
            detail: detail.to_string(),
            weight: w,
        });
    }
}

/// Map the legacy penalty tier onto an action (for callers that only have one).
pub fn action_from_penalty(p: Penalty) -> Action {
    match p {
        Penalty::Warn => Action::Warn,
        Penalty::Cancel => Action::Cancel,
        Penalty::Rubberband => Action::Rubberband,
        Penalty::Kick => Action::Kick,
        Penalty::Ban => Action::Ban,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_cfg() -> Config {
        Config {
            audit_path: String::new(),
            ..Config::default()
        }
    }

    fn fresh(path: &str) -> AutoModerator {
        let _ = fs::remove_file(path);
        AutoModerator::new(path, temp_cfg())
    }

    #[test]
    fn legit_player_is_allowed() {
        let mut m = fresh("/tmp/bc_am_legit.json");
        let legit = Features {
            speed: 4.0,
            reach: 3.0,
            ..Default::default()
        };
        let d = m.observe("steve", &legit);
        assert_eq!(d.action, Action::Allow);
        assert!(d.risk < 0.3);
    }

    #[test]
    fn blatant_cheat_escalates() {
        let mut m = fresh("/tmp/bc_am_cheat.json");
        let cheat = Features {
            speed: 50.0,
            reach: 8.0,
            timer_drift: 0.5,
            ..Default::default()
        };
        let mut last = Action::Allow;
        for _ in 0..8 {
            last = m.observe("griefer", &cheat).action;
        }
        assert!(last.rank() >= Action::Kick.rank());
    }

    #[test]
    fn risk_decays_when_clean() {
        let mut m = fresh("/tmp/bc_am_decay.json");
        let cheat = Features {
            speed: 50.0,
            reach: 8.0,
            ..Default::default()
        };
        let _ = m.observe("bob", &cheat);
        let high = m.players.get("bob").map(|p| p.risk).unwrap_or(0.0);
        let legit = Features {
            speed: 4.0,
            reach: 3.0,
            ..Default::default()
        };
        for _ in 0..10 {
            let _ = m.observe("bob", &legit);
        }
        let low = m.players.get("bob").map(|p| p.risk).unwrap_or(0.0);
        assert!(low < high, "risk should decay from {high} to {low}");
    }

    #[test]
    fn decision_is_explained() {
        let mut m = fresh("/tmp/bc_am_explain.json");
        let cheat = Features {
            reach: 9.0,
            speed: 40.0,
            ..Default::default()
        };
        let d = m.observe("x", &cheat);
        assert_ne!(d.reasons.len(), 0);
        assert!(d.evidence.iter().any(|v| v.code == "reach"));
    }
}
