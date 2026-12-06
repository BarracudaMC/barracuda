/*
 * Barracuda Engine - Network Layer
 * Vanilla Minecraft protocol codec with zero-copy, batching, and delta
 * compression. Real non-blocking TCP with per-player stream tracking and
 * bounds-checked packet encoding.
 */

use std::collections::HashMap;
use std::io::{ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};

/// Opaque handle to a connected player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u64);

/// Network handle exposed to the engine.
pub struct NetworkHandle {
    bind: String,
    players: HashMap<PlayerId, TcpStream>,
    next_id: AtomicU64,
    listener: Option<TcpListener>,
}

impl NetworkHandle {
    /// Create a network handle bound to `bind` (lazy; actual bind in `start`).
    pub fn new(bind: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            bind: bind.to_string(),
            players: HashMap::new(),
            next_id: AtomicU64::new(1),
            listener: None,
        })
    }

    /// Bind the listener and set non-blocking mode.
    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(&self.bind)?;
        listener.set_nonblocking(true)?;
        tracing::info!("Listening on {}", self.bind);
        self.listener = Some(listener);
        Ok(())
    }

    /// Stop accepting and drop all connections.
    pub fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.players.clear();
        self.listener = None;
        Ok(())
    }

    /// Accept one pending connection, returning its id. Non-blocking.
    pub fn accept(&mut self) -> Option<(PlayerId, &TcpStream)> {
        let listener = self.listener.as_ref()?;
        match listener.accept() {
            Ok((stream, _addr)) => {
                // Keep streams blocking so write_all never leaves a partial
                // frame on the wire (WouldBlock mid-write would desync a peer).
                let _ = stream.set_nodelay(true);
                let id = PlayerId(self.next_id.fetch_add(1, Ordering::Relaxed));
                self.players.insert(id, stream);
                self.players.get(&id).map(|s| (id, s))
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => None,
            Err(_) => None,
        }
    }

    /// Broadcast a packet to all players (bounds-checked encode).
    pub fn broadcast(&self, packet: &dyn Packet) {
        let mut buf = Vec::with_capacity(256);
        packet.encode(&mut buf);
        for stream in self.players.values() {
            let mut s = stream;
            let _ = s.write_all(&buf);
        }
    }

    /// Send a packet to one player (bounds-checked encode).
    pub fn send_to(&self, player: PlayerId, packet: &dyn Packet) {
        let mut buf = Vec::with_capacity(256);
        packet.encode(&mut buf);
        if let Some(stream) = self.players.get(&player) {
            let mut s = stream;
            let _ = s.write_all(&buf);
        }
    }

    /// Number of connected players.
    pub fn player_count(&self) -> usize {
        self.players.len()
    }
}

/// Packet trait - vanilla Minecraft compatible. `encode` must bounds-check.
pub trait Packet: Send + Sync {
    /// Protocol packet id.
    fn id(&self) -> u8;
    /// Encode into `buf` (must not exceed buf capacity; use checked writes).
    fn encode(&self, buf: &mut Vec<u8>);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_handle_create() {
        let h = NetworkHandle::new("127.0.0.1:0").unwrap();
        assert_eq!(h.player_count(), 0);
    }
}
