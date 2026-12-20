//! Anti-VPN: classify connections as VPN / Hosting / Residential / Tor / Unknown.
//! Reuses the shared CIDR trie from `cidr.rs`.

use crate::cidr::{CidrEntry, CidrTrie};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// Classification of an IP's network type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VpnClass {
    Clean,
    Vpn,
    Hosting,
    Tor,
    Unknown,
}

/// Verdict for an IP checked against VPN lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VpnVerdict {
    Clean,
    Flagged(VpnClass),
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VpnAction {
    Kick,
    Limbo,
    Allow,
}

impl Default for VpnAction {
    fn default() -> Self {
        VpnAction::Limbo
    }
}

/// The Anti-VPN checker.
pub struct AntiVpn {
    vpn_list: CidrTrie,
    hosting_list: CidrTrie,
    tor_list: CidrTrie,
    action: VpnAction,
    score_threshold: f32,
    kick_message: String,
}

impl AntiVpn {
    pub fn new() -> Self {
        Self {
            vpn_list: CidrTrie::new(),
            hosting_list: CidrTrie::new(),
            tor_list: CidrTrie::new(),
            action: VpnAction::default(),
            score_threshold: 0.7,
            kick_message: "VPN connections are not allowed".to_string(),
        }
    }

    pub fn load_vpn_list(&mut self, cidrs: Vec<CidrEntry>) {
        for c in cidrs {
            self.vpn_list.insert(c);
        }
    }

    pub fn load_hosting_list(&mut self, cidrs: Vec<CidrEntry>) {
        for c in cidrs {
            self.hosting_list.insert(c);
        }
    }

    pub fn load_tor_list(&mut self, cidrs: Vec<CidrEntry>) {
        for c in cidrs {
            self.tor_list.insert(c);
        }
    }

    /// Classify an IP.
    pub fn classify(&self, ip: IpAddr) -> VpnClass {
        if self.tor_list.contains(ip).is_some() {
            return VpnClass::Tor;
        }
        if self.vpn_list.contains(ip).is_some() {
            return VpnClass::Vpn;
        }
        if self.hosting_list.contains(ip).is_some() {
            return VpnClass::Hosting;
        }
        VpnClass::Clean
    }

    /// Check an IP and return a verdict.
    pub fn check(&self, ip: IpAddr) -> VpnVerdict {
        match self.classify(ip) {
            VpnClass::Clean => VpnVerdict::Clean,
            VpnClass::Unknown => VpnVerdict::Unknown,
            class => VpnVerdict::Flagged(class),
        }
    }

    pub fn kick_message(&self) -> &str {
        &self.kick_message
    }
}

impl Default for AntiVpn {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn vpn_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(141, 101, 0, 50)) // example VPN range
    }

    fn hosting_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(52, 0, 0, 50)) // example AWS range
    }

    fn tor_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(185, 220, 101, 50)) // example Tor exit
    }

    fn home_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50))
    }

    #[test]
    fn vpn_classified() {
        let mut av = AntiVpn::new();
        av.load_vpn_list(vec![CidrEntry::new(
            IpAddr::V4(Ipv4Addr::new(141, 101, 0, 0)),
            24,
        )]);
        assert_eq!(av.classify(vpn_ip()), VpnClass::Vpn);
        assert_eq!(av.classify(home_ip()), VpnClass::Clean);
    }

    #[test]
    fn hosting_classified() {
        let mut av = AntiVpn::new();
        av.load_hosting_list(vec![CidrEntry::new(
            IpAddr::V4(Ipv4Addr::new(52, 0, 0, 0)),
            24,
        )]);
        assert_eq!(av.classify(hosting_ip()), VpnClass::Hosting);
    }

    #[test]
    fn tor_classified() {
        let mut av = AntiVpn::new();
        av.load_tor_list(vec![CidrEntry::new(
            IpAddr::V4(Ipv4Addr::new(185, 220, 101, 0)),
            24,
        )]);
        assert_eq!(av.classify(tor_ip()), VpnClass::Tor);
    }

    #[test]
    fn check_clean() {
        let av = AntiVpn::new();
        assert!(matches!(av.check(home_ip()), VpnVerdict::Clean));
    }
}
