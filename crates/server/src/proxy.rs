//! crates/server/src/proxy.rs
//! Proxy / Bungeecord-like backend routing (transparent forward mode).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxyBackend {
    pub id: String,
    pub addr: String,
    pub motd: String,
    pub players: u32,
    pub max_players: u32,
    pub ping_ms: u32,
    pub online: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProxyMode {
    Forward,
    Redirect,
    Disabled,
}

impl Default for ProxyMode {
    fn default() -> Self {
        ProxyMode::Disabled
    }
}

pub struct ProxyManager {
    backends: HashMap<String, ProxyBackend>,
    mode: ProxyMode,
    fallback: Option<String>,
    ping_interval_sec: u32,
}

static PROXY: Lazy<Mutex<ProxyManager>> = Lazy::new(|| {
    Mutex::new(ProxyManager {
        backends: HashMap::new(),
        mode: ProxyMode::Disabled,
        fallback: None,
        ping_interval_sec: 10,
    })
});

impl ProxyManager {
    pub fn add_backend(&mut self, backend: ProxyBackend) {
        self.backends.insert(backend.id.clone(), backend);
    }

    pub fn remove_backend(&mut self, id: &str) {
        self.backends.remove(id);
    }

    pub fn select_backend(&self) -> Option<&ProxyBackend> {
        if self.mode == ProxyMode::Disabled {
            return None;
        }
        let online: Vec<&ProxyBackend> = self.backends.values()
            .filter(|b| b.online)
            .collect();
        if online.is_empty() {
            return self.fallback.as_ref().and_then(|f| self.backends.get(f));
        }
        // Least-connected selection.
        online.into_iter().min_by_key(|b| b.players)
    }

    pub fn route_player(&self, _player_id: u32) -> Option<String> {
        self.select_backend().map(|b| b.addr.clone())
    }

    pub fn ping_backend(&mut self, id: &str, ping_ms: u32) {
        if let Some(b) = self.backends.get_mut(id) {
            b.ping_ms = ping_ms;
        }
    }

    pub fn set_online(&mut self, id: &str, online: bool) {
        if let Some(b) = self.backends.get_mut(id) {
            b.online = online;
        }
    }
}

pub fn add_backend(backend: ProxyBackend) {
    PROXY.lock().unwrap().add_backend(backend);
}

pub fn remove_backend(id: &str) {
    PROXY.lock().unwrap().remove_backend(id);
}

pub fn route_player(player_id: u32) -> Option<String> {
    PROXY.lock().unwrap().route_player(player_id)
}

pub fn set_mode(mode: ProxyMode) {
    PROXY.lock().unwrap().mode = mode;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proxy_select_backend() {
        let mut pm = ProxyManager {
            backends: HashMap::new(),
            mode: ProxyMode::Forward,
            fallback: None,
            ping_interval_sec: 10,
        };
        pm.add_backend(ProxyBackend {
            id: "s1".to_string(),
            addr: "127.0.0.1:25566".to_string(),
            motd: "Server 1".to_string(),
            players: 5,
            max_players: 100,
            ping_ms: 10,
            online: true,
        });
        pm.add_backend(ProxyBackend {
            id: "s2".to_string(),
            addr: "127.0.0.1:25567".to_string(),
            motd: "Server 2".to_string(),
            players: 2,
            max_players: 100,
            ping_ms: 20,
            online: true,
        });
        let selected = pm.select_backend().unwrap();
        assert_eq!(selected.id, "s2"); // least connected
    }
}
