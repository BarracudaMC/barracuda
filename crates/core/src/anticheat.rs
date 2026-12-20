//! Per-player rolling stats + O(1) anticheat check stack.
//! Mirrors the C `bc_ac_*` API. No allocation in the hot path (fixed rings).

use serde::{Deserialize, Serialize};

/// A feature sample fed to the anticheat each tick.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct AcSample {
    pub pos_delta: f32,
    pub speed: f32,
    pub vy: f32,
    pub fall: f32,
    pub look_delta: f32,
    pub packet_rate: f32,
    pub swing_rate: f32,
    pub reach: f32,
    pub timer_drift: f32,
}

const AC_RING: usize = 64;

/// A detected violation.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AcViolation {
    pub check_id: u32,
    pub score: f32,
    pub evidence: [u8; 64],
}

impl Default for AcViolation {
    fn default() -> Self {
        Self {
            check_id: 0,
            score: 0.0,
            evidence: [0u8; 64],
        }
    }
}

/// Penalty tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcPenalty {
    Warn = 0,
    Cancel = 1,
    Rubberband = 2,
    Kick = 3,
    Ban = 4,
}

impl From<u8> for AcPenalty {
    fn from(v: u8) -> Self {
        match v {
            0 => AcPenalty::Warn,
            1 => AcPenalty::Cancel,
            2 => AcPenalty::Rubberband,
            3 => AcPenalty::Kick,
            _ => AcPenalty::Ban,
        }
    }
}

/// The anticheat state (per-player).
pub struct Ac {
    ring: [AcSample; AC_RING],
    head: usize,
    count: usize,
    max_speed: f32,
    max_vy: f32,
    max_reach: f32,
    max_timer_drift: f32,
    max_packet_rate: f32,
    max_swing_rate: f32,
}

impl Ac {
    pub fn new() -> Self {
        Self {
            ring: [AcSample::default(); AC_RING],
            head: 0,
            count: 0,
            max_speed: 0.0,
            max_vy: 0.0,
            max_reach: 0.0,
            max_timer_drift: 0.0,
            max_packet_rate: 0.0,
            max_swing_rate: 0.0,
        }
    }

    pub fn feed(&mut self, s: &AcSample) {
        self.ring[self.head] = *s;
        self.head = (self.head + 1) % AC_RING;
        if self.count < AC_RING {
            self.count += 1;
        }

        // Rolling maxima with decay.
        self.max_speed *= 0.95;
        self.max_vy *= 0.95;
        self.max_reach *= 0.98;
        self.max_timer_drift *= 0.98;
        self.max_packet_rate *= 0.9;
        self.max_swing_rate *= 0.9;

        if s.speed > self.max_speed {
            self.max_speed = s.speed;
        }
        if s.vy > self.max_vy {
            self.max_vy = s.vy;
        }
        if s.reach > self.max_reach {
            self.max_reach = s.reach;
        }
        if s.timer_drift > self.max_timer_drift {
            self.max_timer_drift = s.timer_drift;
        }
        if s.packet_rate > self.max_packet_rate {
            self.max_packet_rate = s.packet_rate;
        }
        if s.swing_rate > self.max_swing_rate {
            self.max_swing_rate = s.swing_rate;
        }
    }

    /// Run the O(1) check stack. Returns a violation if any check triggers.
    pub fn eval(&mut self) -> Option<AcViolation> {
        // Speed check.
        if self.max_speed > 1.2 {
            return Some(AcViolation {
                check_id: 1,
                score: self.max_speed,
                evidence: b"speed>\0".to_vec().try_into().unwrap_or([0u8; 64]),
            });
        }
        // Fly check (positive vy without fall).
        if self.max_vy > 0.5 && self.count > 0 {
            let last = self.ring[(self.head + AC_RING - 1) % AC_RING];
            if last.fall < 0.0 {
                return Some(AcViolation {
                    check_id: 2,
                    score: self.max_vy,
                    evidence: b"fly>\0".to_vec().try_into().unwrap_or([0u8; 64]),
                });
            }
        }
        // Reach check.
        if self.max_reach > 4.5 {
            return Some(AcViolation {
                check_id: 3,
                score: self.max_reach,
                evidence: b"reach>\0".to_vec().try_into().unwrap_or([0u8; 64]),
            });
        }
        // Packet rate spam.
        if self.max_packet_rate > 200.0 {
            return Some(AcViolation {
                check_id: 4,
                score: self.max_packet_rate,
                evidence: b"packet_rate>\0".to_vec().try_into().unwrap_or([0u8; 64]),
            });
        }
        // Timer drift.
        if self.max_timer_drift > 500.0 {
            return Some(AcViolation {
                check_id: 5,
                score: self.max_timer_drift,
                evidence: b"timer_drift>\0".to_vec().try_into().unwrap_or([0u8; 64]),
            });
        }
        None
    }
}

impl Default for Ac {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_check_triggers() {
        let mut ac = Ac::new();
        ac.feed(&AcSample {
            speed: 2.0,
            ..Default::default()
        });
        let v = ac.eval();
        assert!(v.is_some());
        assert_eq!(v.unwrap().check_id, 1);
    }

    #[test]
    fn legit_sample_no_violation() {
        let mut ac = Ac::new();
        ac.feed(&AcSample {
            speed: 4.0,
            reach: 3.0,
            packet_rate: 20.0,
            ..Default::default()
        });
        assert!(ac.eval().is_none());
    }

    #[test]
    fn reach_check_triggers() {
        let mut ac = Ac::new();
        ac.feed(&AcSample {
            reach: 6.0,
            ..Default::default()
        });
        assert!(ac.eval().unwrap().check_id == 3);
    }
}
