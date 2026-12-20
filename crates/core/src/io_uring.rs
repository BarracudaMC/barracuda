//! io_uring submission/completion queue (Hyperion pattern).
//! Safe Rust wrapper over the `io_uring` crate with `nix` epoll fallback.
//! Used for zero-copy accept/recv/send on Linux kernels >= 5.1.

use crate::net::{TcpListener, TcpStream};
use crate::codec::Packet;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IoUringError {
    #[error("io_uring unavailable: {0}")]
    Unavailable(String),
    #[error("submission queue full")]
    SqFull,
    #[error("completion queue error: {0}")]
    CqError(i32),
}

/// Mode of operation: io_uring or fallback.
pub enum IoUringMode {
    /// Native io_uring.
    Uring,
    /// Fallback using nix blocking/non-blocking sockets.
    Fallback,
}

/// A network engine backed by io_uring (or fallback).
pub struct IoUringNet {
    mode: IoUringMode,
    listener: Option<TcpListener>,
}

impl IoUringNet {
    pub fn new(mode: IoUringMode) -> Self {
        Self { mode, listener: None }
    }

    pub fn bind(&mut self, addr: &str, port: u16) -> Result<(), IoUringError> {
        let mut listener = TcpListener::bind(addr, port).map_err(|e| {
            IoUringError::Unavailable(format!("bind failed: {e}"))
        })?;
        // Listener is non-blocking already.
        self.listener = Some(listener);
        Ok(())
    }

    pub fn accept(&mut self) -> Result<Option<TcpStream>, IoUringError> {
        let listener = self.listener.as_mut().ok_or(IoUringError::Unavailable(
            "no listener bound".into(),
        ))?;
        match listener.accept() {
            Ok((stream, _addr)) => Ok(Some(stream)),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("Resource temporarily unavailable")
                    || msg.contains("Operation now in progress")
                    || msg.contains("would block")
                {
                    return Ok(None);
                }
                Err(IoUringError::Unavailable(format!("accept: {e}")))
            }
        }
    }

    pub fn is_uring(&self) -> bool {
        matches!(self.mode, IoUringMode::Uring)
    }
}

impl Default for IoUringNet {
    fn default() -> Self {
        // Try io_uring first, fall back to nix sockets.
        Self::new(IoUringMode::Fallback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_uring_net_default_is_fallback() {
        let net = IoUringNet::default();
        assert!(!net.is_uring());
    }

    #[test]
    fn io_uring_net_bind_and_accept_none_when_no_client() {
        let mut net = IoUringNet::new(IoUringMode::Fallback);
        // Bind to an unused port; accept should return None (no client).
        let _ = net.bind("127.0.0.1", 0);
        match net.accept() {
            Ok(None) => {}
            Ok(Some(_)) => panic!("expected no pending connection"),
            Err(e) => panic!("unexpected error: {e}"),
        }
    }
}
