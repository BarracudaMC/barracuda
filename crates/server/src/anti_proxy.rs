//! crates/server/src/anti_proxy.rs
//! Anti-Proxy engine integration (server-side).

use crate::core::anti_proxy::{AntiProxy, ProxyVerdict};
use std::net::IpAddr;
use std::sync::Mutex;
use once_cell::sync::Lazy;

static ANTI_PROXY: Lazy<Mutex<AntiProxy>> = Lazy::new(|| Mutex::new(AntiProxy::new()));

pub fn check(ip: IpAddr) -> ProxyVerdict {
    ANTI_PROXY.lock().unwrap().check(ip)
}

pub fn load_deny_list(cidrs: Vec<crate::core::cidr::CidrEntry>) {
    ANTI_PROXY.lock().unwrap().load_deny_list(cidrs);
}

pub fn load_allow_list(cidrs: Vec<crate::core::cidr::CidrEntry>) {
    ANTI_PROXY.lock().unwrap().load_allow_list(cidrs);
}

pub fn kick_message() -> String {
    ANTI_PROXY.lock().unwrap().kick_message().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;
    #[test]
    fn anti_proxy_allow_default() {
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1));
        assert_eq!(check(ip), ProxyVerdict::Allow);
    }
}
