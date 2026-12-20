//! crates/server/src/limbo.rs
//! Limbo: pre-auth waiting room. Players wait until approved/authenticated.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimboPlayer {
    pub ip: String,
    pub uuid: [u8; 16],
    pub joined_at_ms: u64,
    pub approved: bool,
    pub reject_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LimboState {
    pub enabled: bool,
    pub timeout_sec: u32,
    pub require_auth: bool,
    pub lobby_message: String,
    pub allow_chat: bool,
    pub auto_approve_local: bool,
    pub players: HashMap<u32, LimboPlayer>,
}

static LIMBO: Lazy<Mutex<LimboState>> = Lazy::new(|| {
    Mutex::new(LimboState {
        enabled: true,
        timeout_sec: 30,
        require_auth: false,
        lobby_message: "Authenticating...".to_string(),
        allow_chat: true,
        auto_approve_local: true,
        players: HashMap::new(),
    })
});

impl LimboState {
    pub fn now_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    pub fn join(&mut self, player_id: u32, ip: String, uuid: [u8; 16]) {
        if !self.enabled {
            return;
        }
        self.players.insert(player_id, LimboPlayer {
            ip,
            uuid,
            joined_at_ms: Self::now_ms(),
            approved: self.auto_approve_local,
            reject_reason: None,
        });
    }

    pub fn approve(&mut self, player_id: u32) -> bool {
        if let Some(p) = self.players.get_mut(&player_id) {
            p.approved = true;
            true
        } else {
            false
        }
    }

    pub fn reject(&mut self, player_id: u32, reason: &str) -> bool {
        if let Some(p) = self.players.get_mut(&player_id) {
            p.approved = false;
            p.reject_reason = Some(reason.to_string());
            true
        } else {
            false
        }
    }

    pub fn is_approved(&self, player_id: u32) -> bool {
        self.players.get(&player_id).map(|p| p.approved).unwrap_or(false)
    }

    pub fn is_in_limbo(&self, player_id: u32) -> bool {
        self.players.contains_key(&player_id)
    }

    pub fn remove(&mut self, player_id: u32) {
        self.players.remove(&player_id);
    }

    pub fn check_timeouts(&mut self) {
        let now = Self::now_ms();
        let timed_out: Vec<u32> = self.players.iter()
            .filter(|(_, p)| {
                !p.approved &&
                now - p.joined_at_ms > (self.timeout_sec as u64) * 1000
            })
            .map(|(id, _)| *id)
            .collect();
        for id in timed_out {
            self.players.remove(&id);
        }
    }

    pub fn lobby_message(&self) -> &str {
        &self.lobby_message
    }
}

pub fn join(player_id: u32, ip: String, uuid: [u8; 16]) {
    LIMBO.lock().unwrap().join(player_id, ip, uuid);
}

pub fn approve(player_id: u32) -> bool {
    LIMBO.lock().unwrap().approve(player_id)
}

pub fn reject(player_id: u32, reason: &str) -> bool {
    LIMBO.lock().unwrap().reject(player_id, reason)
}

pub fn is_approved(player_id: u32) -> bool {
    LIMBO.lock().unwrap().is_approved(player_id)
}

pub fn is_in_limbo(player_id: u32) -> bool {
    LIMBO.lock().unwrap().is_in_limbo(player_id)
}

pub fn remove(player_id: u32) {
    LIMBO.lock().unwrap().remove(player_id);
}

pub fn check_timeouts() {
    LIMBO.lock().unwrap().check_timeouts();
}

pub fn lobby_message() -> String {
    LIMBO.lock().unwrap().lobby_message().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limbo_join_and_approve() {
        join(1, "127.0.0.1".to_string(), [0u8; 16]);
        assert!(is_in_limbo(1));
        assert!(!is_approved(1));
        assert!(approve(1));
        assert!(is_approved(1));
    }

    #[test]
    fn limbo_reject() {
        join(2, "127.0.0.1".to_string(), [0u8; 16]);
        assert!(reject(2, "Too many connections"));
        assert!(!is_approved(2));
    }

    #[test]
    fn limbo_timeout() {
        let mut state = LIMBO.lock().unwrap();
        state.timeout_sec = 0; // immediate timeout
        drop(state);
        join(3, "127.0.0.1".to_string(), [0u8; 16]);
        check_timeouts();
        assert!(!is_in_limbo(3));
    }
}
