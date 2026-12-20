//! crates/server/src/anti_ddos.rs
//! Anti-DDoS engine integration (server-side).

use crate::core::anti_ddos::{AntiDDoS, DDoSVerdict};
use std::net::IpAddr;
use std::sync::Mutex;
use once_cell::sync::Lazy;

static ANTI_DDOS: Lazy<Mutex<AntiDDoS>> = Lazy::new(|| Mutex::new(AntiDDoS::new()));

pub fn check_connect(ip: IpAddr) -> DDoSVerdict {
    ANTI_DDOS.lock().unwrap().check_connect(ip)
}

pub fn check_packet(ip: IpAddr, size: usize) -> bool {
    ANTI_DDOS.lock().unwrap().check_packet(ip, size)
}

pub fn record_violation(ip: IpAddr) {
    ANTI_DDOS.lock().unwrap().record_violation(ip);
}

pub fn release_connection(ip: &IpAddr) {
    ANTI_DDOS.lock().unwrap().release_connection(ip);
}

pub fn create_challenge(ip: IpAddr) -> [u8; 32] {
    ANTI_DDOS.lock().unwrap().create_challenge(ip)
}

pub fn verify_challenge(ip: IpAddr, challenge: &[u8; 32], nonce: u64) -> bool {
    ANTI_DDOS.lock().unwrap().verify_challenge(ip, challenge, nonce)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;
    #[test]
    fn anti_ddos_allow() {
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
        assert_eq!(check_connect(ip), DDoSVerdict::Allow);
    }
}
