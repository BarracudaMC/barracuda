//! crates/server/src/anti_vpn.rs
//! Anti-VPN engine integration (server-side).

use crate::core::anti_vpn::{AntiVpn, VpnClass, VpnVerdict};
use std::net::IpAddr;
use std::sync::Mutex;
use once_cell::sync::Lazy;

static ANTI_VPN: Lazy<Mutex<AntiVpn>> = Lazy::new(|| Mutex::new(AntiVpn::new()));

pub fn check(ip: IpAddr) -> VpnVerdict {
    ANTI_VPN.lock().unwrap().check(ip)
}

pub fn classify(ip: IpAddr) -> VpnClass {
    ANTI_VPN.lock().unwrap().classify(ip)
}

pub fn load_vpn_list(cidrs: Vec<crate::core::cidr::CidrEntry>) {
    ANTI_VPN.lock().unwrap().load_vpn_list(cidrs);
}

pub fn load_hosting_list(cidrs: Vec<crate::core::cidr::CidrEntry>) {
    ANTI_VPN.lock().unwrap().load_hosting_list(cidrs);
}

pub fn load_tor_list(cidrs: Vec<crate::core::cidr::CidrEntry>) {
    ANTI_VPN.lock().unwrap().load_tor_list(cidrs);
}

pub fn kick_message() -> String {
    ANTI_VPN.lock().unwrap().kick_message().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;
    #[test]
    fn anti_vpn_clean_default() {
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
        assert!(matches!(check(ip), VpnVerdict::Clean));
    }
}
