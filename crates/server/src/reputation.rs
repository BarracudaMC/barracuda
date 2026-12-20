//! crates/server/src/reputation.rs
//! Shared reputation base for Anti-Proxy + Anti-VPN.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use once_cell::sync::Lazy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reputation {
    Clean,
    Suspicious,
    Malicious,
    Trusted,
}

static REPUTATION: Lazy<Mutex<HashMap<IpAddr, Reputation>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn set(ip: IpAddr, rep: Reputation) {
    REPUTATION.lock().unwrap().insert(ip, rep);
}

pub fn get(ip: IpAddr) -> Reputation {
    REPUTATION.lock().unwrap().get(&ip).copied().unwrap_or(Reputation::Clean)
}

pub fn clear() {
    REPUTATION.lock().unwrap().clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;
    #[test]
    fn reputation_get_set() {
        let ip = IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4));
        assert_eq!(get(ip), Reputation::Clean);
        set(ip, Reputation::Malicious);
        assert_eq!(get(ip), Reputation::Malicious);
    }
}
