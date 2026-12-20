//! Anti-Proxy: detect connections from known proxy/datacenter IP ranges.
//! Uses the shared CIDR trie from `cidr.rs`.

use crate::cidr::{CidrEntry, CidrTrie};
use serde::{Deserialize, Serialize};
use std::net::IpAddr;

/// Verdict for an IP checked against proxy lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProxyVerdict {
    Allow,
    Deny,
    Limbo,
    Shadow,
}

/// The Anti-Proxy checker.
pub struct AntiProxy {
    deny_list: CidrTrie,
    allow_list: CidrTrie,
    action: ProxyAction,
    kick_message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProxyAction {
    Kick,
    Limbo,
    Allow,
    Shadow,
}

impl Default for ProxyAction {
    fn default() -> Self {
        ProxyAction::Limbo
    }
}

impl AntiProxy {
    pub fn new() -> Self {
        Self {
            deny_list: CidrTrie::new(),
            allow_list: CidrTrie::new(),
            action: ProxyAction::default(),
            kick_message: "Proxy connections are not allowed".to_string(),
        }
    }

    pub fn load_deny_list(&mut self, cidrs: Vec<CidrEntry>) {
        for c in cidrs {
            self.deny_list.insert(c);
        }
    }

    pub fn load_allow_list(&mut self, cidrs: Vec<CidrEntry>) {
        for c in cidrs {
            self.allow_list.insert(c);
        }
    }

    /// Check an IP. Allow-list takes precedence over deny-list.
    pub fn check(&self, ip: IpAddr) -> ProxyVerdict {
        // Allow-list always wins.
        if self.allow_list.contains(ip).is_some() {
            return ProxyVerdict::Allow;
        }
        if self.deny_list.contains(ip).is_some() {
            match self.action {
                ProxyAction::Kick => ProxyVerdict::Deny,
                ProxyAction::Limbo => ProxyVerdict::Limbo,
                ProxyAction::Allow => ProxyVerdict::Allow,
                ProxyAction::Shadow => ProxyVerdict::Shadow,
            }
        } else {
            ProxyVerdict::Allow
        }
    }

    pub fn kick_message(&self) -> &str {
        &self.kick_message
    }
}

impl Default for AntiProxy {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn proxy_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(185, 220, 100, 50)) // example proxy range
    }

    fn home_ip() -> IpAddr {
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50))
    }

    #[test]
    fn deny_list_blocks_proxy() {
        let mut ap = AntiProxy::new();
        ap.load_deny_list(vec![CidrEntry::new(
            IpAddr::V4(Ipv4Addr::new(185, 220, 100, 0)),
            24,
        )]);
        assert_eq!(ap.check(proxy_ip()), ProxyVerdict::Limbo); // default action
        assert_eq!(ap.check(home_ip()), ProxyVerdict::Allow);
    }

    #[test]
    fn allow_list_overrides_deny() {
        let mut ap = AntiProxy::new();
        ap.load_deny_list(vec![CidrEntry::new(
            IpAddr::V4(Ipv4Addr::new(185, 220, 100, 0)),
            24,
        )]);
        ap.load_allow_list(vec![CidrEntry::new(proxy_ip(), 32)]);
        assert_eq!(ap.check(proxy_ip()), ProxyVerdict::Allow);
    }

    #[test]
    fn kick_action() {
        let mut ap = AntiProxy::new();
        ap.action = ProxyAction::Kick;
        ap.load_deny_list(vec![CidrEntry::new(
            IpAddr::V4(Ipv4Addr::new(185, 220, 100, 0)),
            24,
        )]);
        assert_eq!(ap.check(proxy_ip()), ProxyVerdict::Deny);
    }
}
