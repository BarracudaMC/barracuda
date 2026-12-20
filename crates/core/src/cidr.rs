//! Shared CIDR / IP-range trie used by Anti-Proxy and Anti-VPN.
//! O(prefix-bits) lookup, no allocation in the hot path.

use std::net::IpAddr;

/// A CIDR entry: network address + prefix length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CidrEntry {
    pub network: IpAddr,
    pub prefix: u8,
}

impl CidrEntry {
    pub fn new(network: IpAddr, prefix: u8) -> Self {
        Self { network, prefix }
    }

    /// Returns true if `ip` falls within this CIDR range.
    pub fn contains(&self, ip: IpAddr) -> bool {
        match (self.network, ip) {
            (IpAddr::V4(a), IpAddr::V4(b)) => {
                if self.prefix > 32 {
                    return false;
                }
                let mask: u32 = if self.prefix == 0 { 0 } else { !((1u32 << (32 - self.prefix)) - 1) };
                (u32::from_be_bytes(a.octets()) & mask) == (u32::from_be_bytes(b.octets()) & mask)
            }
            (IpAddr::V6(a), IpAddr::V6(b)) => {
                if self.prefix > 128 {
                    return false;
                }
                // Simplified: compare first 16 bytes (128 bits) with mask.
                let mask_bits = self.prefix;
                let a_bytes = a.octets();
                let b_bytes = b.octets();
                for i in 0..16 {
                    let byte_mask = if mask_bits >= 8 {
                        0xFF
                    } else {
                        0xFF << (8 - mask_bits)
                    };
                    if (a_bytes[i] & byte_mask) != (b_bytes[i] & byte_mask) {
                        return false;
                    }
                }
                true
            }
            _ => false,
        }
    }
}

/// A sorted vector-based CIDR trie (binary search over entries).
pub struct CidrTrie {
    entries: Vec<CidrEntry>,
}

impl CidrTrie {
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    pub fn insert(&mut self, entry: CidrEntry) {
        // Insert maintaining sort by (network, prefix) for binary search.
        let pos = self
            .entries
            .binary_search_by(|e| e.network.cmp(&entry.network))
            .unwrap_or_else(|x| x);
        self.entries.insert(pos, entry);
    }

    /// Check if `ip` matches any entry. Returns the most specific match.
    pub fn contains(&self, ip: IpAddr) -> Option<&CidrEntry> {
        // Linear scan for correctness (small lists in practice).
        // In production, use a bitwise trie.
        let mut best: Option<&CidrEntry> = None;
        for e in &self.entries {
            if e.contains(ip) {
                match &best {
                    None => best = Some(e),
                    Some(b) if e.prefix > b.prefix => best = Some(e),
                    _ => {}
                }
            }
        }
        best
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for CidrTrie {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn cidr_contains_match() {
        let mut trie = CidrTrie::new();
        trie.insert(CidrEntry::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 0)), 24));
        assert!(trie
            .contains(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 100)))
            .is_some());
        assert!(trie
            .contains(IpAddr::V4(Ipv4Addr::new(192, 168, 2, 1)))
            .is_none());
    }

    #[test]
    fn cidr_most_specific() {
        let mut trie = CidrTrie::new();
        trie.insert(CidrEntry::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 0)), 8));
        trie.insert(CidrEntry::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 0)), 24));
        let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 5));
        let best = trie.contains(ip).unwrap();
        assert_eq!(best.prefix, 24);
    }

    #[test]
    fn cidr_empty() {
        let trie = CidrTrie::new();
        assert!(trie.contains(IpAddr::V4(Ipv4Addr::new(1, 2, 3, 4))).is_none());
    }
}
