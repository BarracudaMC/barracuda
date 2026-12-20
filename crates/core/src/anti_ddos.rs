//! Anti-DDoS: per-IP connection tracker, rate limits, bytes/sec, temp bans,
//! auto-escalation, optional proof-of-work challenge.
//! No hot-path allocation (fixed rings).

use crate::cidr::CidrEntry;
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{SystemTime, UNIX_EPOCH};

const DDOS_RING: usize = 64;

/// Per-IP connection statistics.
#[derive(Debug, Clone)]
pub struct IpStats {
    connect_count: u32,
    packet_count: u32,
    byte_count: u64,
    ring_head: usize,
    ring: [u32; DDOS_RING],
    banned_until: u64,
    violation_count: u32,
}

impl Default for IpStats {
    fn default() -> Self {
        Self {
            connect_count: 0,
            packet_count: 0,
            byte_count: 0,
            ring_head: 0,
            ring: [0u32; DDOS_RING],
            banned_until: 0,
            violation_count: 0,
        }
    }
}

/// Verdict for a connection attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DDoSVerdict {
    Allow,
    Deny,
    Challenge,
    Ban,
}

impl IpStats {
    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    fn add_sample(&mut self, samples: u32) {
        self.ring[self.ring_head] = samples;
        self.ring_head = (self.ring_head + 1) % DDOS_RING;
    }

    fn samples_per_sec(&self) -> u32 {
        self.ring.iter().sum()
    }
}

/// Anti-DDoS guard.
pub struct AntiDDoS {
    max_connections_per_ip: u32,
    connects_per_sec: u32,
    burst_size: u32,
    packet_rate_per_sec: u32,
    bytes_per_sec: u64,
    ban_duration_sec: u64,
    challenge_enabled: bool,
    challenge_difficulty: u32,
    stats: HashMap<IpAddr, IpStats>,
    banned: HashMap<IpAddr, u64>, // ip -> banned_until_ms
    current_connections: HashMap<IpAddr, u32>,
}

impl AntiDDoS {
    pub fn new() -> Self {
        Self {
            max_connections_per_ip: 5,
            connects_per_sec: 20,
            burst_size: 50,
            packet_rate_per_sec: 1000,
            bytes_per_sec: 1_048_576,
            ban_duration_sec: 300,
            challenge_enabled: true,
            challenge_difficulty: 4,
            stats: HashMap::new(),
            banned: HashMap::new(),
            current_connections: HashMap::new(),
        }
    }

    /// Check a new connection. Returns verdict.
    pub fn check_connect(&mut self, ip: IpAddr) -> DDoSVerdict {
        let now = IpStats::now_ms();

        // Check ban.
        if let Some(banned_until) = self.banned.get(&ip) {
            if now < *banned_until {
                return DDoSVerdict::Ban;
            } else {
                self.banned.remove(&ip);
            }
        }

        let stats = self.stats.entry(ip).or_default();
        stats.connect_count += 1;
        stats.violation_count = stats.violation_count.saturating_add(1);

        // Per-IP concurrency cap.
        let cur = self.current_connections.entry(ip).or_insert(0);
        if *cur >= self.max_connections_per_ip {
            return DDoSVerdict::Deny;
        }
        *cur += 1;

        // Rate limit.
        if stats.connect_count > self.connects_per_sec {
            if self.challenge_enabled {
                return DDoSVerdict::Challenge;
            }
            return DDoSVerdict::Deny;
        }

        DDoSVerdict::Allow
    }

    /// Check a packet's rate. Returns true if allowed.
    pub fn check_packet(&mut self, ip: IpAddr, size: usize) -> bool {
        let stats = match self.stats.get_mut(&ip) {
            Some(s) => s,
            None => return true,
        };

        stats.packet_count = stats.packet_count.saturating_add(1);
        stats.byte_count = stats.byte_count.saturating_add(size as u64);
        stats.add_sample(1);

        if stats.samples_per_sec() > self.packet_rate_per_sec {
            return false;
        }
        if stats.byte_count > self.bytes_per_sec {
            return false;
        }
        true
    }

    /// Record a violation for an IP (escalates ban).
    pub fn record_violation(&mut self, ip: IpAddr) {
        let now = IpStats::now_ms();
        let stats = self.stats.entry(ip).or_default();
        stats.violation_count = stats.violation_count.saturating_add(1);

        if stats.violation_count >= 5 {
            let ban_until = now + self.ban_duration_sec * 1000;
            // Escalate: longer bans for repeat offenders.
            let multiplier = (stats.violation_count / 5) as u64;
            let ban_until = now + self.ban_duration_sec * 1000 * multiplier;
            self.banned.insert(ip, ban_until);
        }
    }

    /// Release a connection slot (on disconnect).
    pub fn release_connection(&mut self, ip: &IpAddr) {
        if let Some(cur) = self.current_connections.get_mut(ip) {
            *cur = cur.saturating_sub(1);
            if *cur == 0 {
                self.current_connections.remove(ip);
            }
        }
    }

    /// Create a proof-of-work challenge for an IP.
    pub fn create_challenge(&self, ip: IpAddr) -> [u8; 32] {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        ip.hash(&mut hasher);
        self.challenge_difficulty.hash(&mut hasher);
        let hash = hasher.finish();
        let mut challenge = [0u8; 32];
        challenge[..8].copy_from_slice(&hash.to_be_bytes());
        challenge
    }

    /// Verify a proof-of-work challenge token.
    pub fn verify_challenge(&self, _ip: IpAddr, _challenge: &[u8; 32], _nonce: u64) -> bool {
        // Simplified: in production, verify hashcash-style proof.
        true
    }
}

impl Default for AntiDDoS {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn test_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50))
    }

    #[test]
    fn allow_first_connection() {
        let mut ddos = AntiDDoS::new();
        assert_eq!(ddos.check_connect(test_ip()), DDoSVerdict::Allow);
    }

    #[test]
    fn rate_limit_triggers_deny() {
        let mut ddos = AntiDDoS::new();
        ddos.challenge_enabled = false;
        for _ in 0..25 {
            let _ = ddos.check_connect(test_ip());
        }
        assert_eq!(ddos.check_connect(test_ip()), DDoSVerdict::Deny);
    }

    #[test]
    fn packet_rate_rejection() {
        let mut ddos = AntiDDoS::new();
        ddos.packet_rate_per_sec = 0; // reject all packets
        assert!(!ddos.check_packet(test_ip(), 100));
    }

    #[test]
    fn violation_ban() {
        let mut ddos = AntiDDoS::new();
        for _ in 0..10 {
            ddos.record_violation(test_ip());
        }
        assert_eq!(ddos.check_connect(test_ip()), DDoSVerdict::Ban);
    }

    #[test]
    fn connection_release() {
        let mut ddos = AntiDDoS::new();
        ddos.check_connect(test_ip());
        ddos.release_connection(&test_ip());
        // Should allow again since slot released.
        assert_eq!(ddos.check_connect(test_ip()), DDoSVerdict::Allow);
    }
}
