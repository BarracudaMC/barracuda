//! TCP networking via `nix` + `std::net` (no raw `unsafe` syscalls).
//! Non-blocking sockets, TCP_NODELAY, send/recv.

use crate::codec::Packet;
use nix::sys::socket::{setsockopt, sockopt};
use nix::unistd::{read, write, close};

use std::net::{TcpListener as StdTcpListener, TcpStream as StdTcpStream, SocketAddr as StdSocketAddr};
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd};
use std::os::unix::prelude::RawFd;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NetError {
    #[error("nix error: {0}")]
    Nix(#[from] nix::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("address parse failed: {addr}")]
    AddressParse { addr: String },
    #[error("connection closed by peer")]
    ConnectionClosed,
}

pub type NetResult<T> = std::result::Result<T, NetError>;

/// A TCP listener bound to an address.
pub struct TcpListener {
    listener: StdTcpListener,
}

impl TcpListener {
    pub fn bind(addr: &str, port: u16) -> NetResult<Self> {
        let socket_addr: StdSocketAddr = format!("{}:{}", addr, port)
            .parse()
            .map_err(|_| NetError::AddressParse { addr: format!("{}:{}", addr, port) })?;
        let listener = StdTcpListener::bind(socket_addr)?;
        listener.set_nonblocking(true)?;
        
        // Use nix for setsockopt (SO_REUSEADDR, TCP_NODELAY)
        let fd = listener.as_raw_fd();
        setsockopt(&listener, sockopt::ReuseAddr, &true)?;
        setsockopt(&listener, sockopt::TcpNoDelay, &true)?;

        Ok(Self { listener })
    }

    pub fn accept(&self) -> NetResult<(TcpStream, StdSocketAddr)> {
        match self.listener.accept() {
            Ok((stream, addr)) => {
                stream.set_nonblocking(true)?;
                let raw_fd = stream.as_raw_fd();
                // Take ownership of the fd
                let _ = stream.into_raw_fd();
                let tstream = TcpStream::new(raw_fd, addr);
                Ok((tstream, addr))
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                Err(NetError::Io(e))
            }
            Err(e) => Err(e.into()),
        }
    }

    pub fn fd(&self) -> RawFd {
        self.listener.as_raw_fd()
    }
}

impl Drop for TcpListener {
    fn drop(&mut self) {
        let _ = close(self.listener.as_raw_fd());
    }
}

/// A TCP stream (client connection).
pub struct TcpStream {
    fd: RawFd,
    addr: StdSocketAddr,
    stream: StdTcpStream,
}

impl TcpStream {
    pub fn new(fd: RawFd, addr: StdSocketAddr) -> Self {
        let stream = unsafe { StdTcpStream::from_raw_fd(fd) };
        Self { fd, addr, stream }
    }

    pub fn connect(addr: &str, port: u16) -> NetResult<Self> {
        let socket_addr: StdSocketAddr = format!("{}:{}", addr, port)
            .parse()
            .map_err(|_| NetError::AddressParse { addr: format!("{}:{}", addr, port) })?;
        let stream = StdTcpStream::connect(socket_addr)?;
        stream.set_nonblocking(true)?;
        setsockopt(&stream, sockopt::TcpNoDelay, &true)?;
        let fd = stream.as_raw_fd();
        std::mem::forget(stream.try_clone().unwrap());
        Ok(Self {
            fd,
            addr: socket_addr,
            stream,
        })
    }

    pub fn recv(&mut self, buf: &mut [u8]) -> NetResult<usize> {
        use std::io::Read as _;
        match self.stream.read(buf) {
            Ok(0) => Err(NetError::ConnectionClosed),
            Ok(n) => Ok(n),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("Resource temporarily unavailable")
                    || msg.contains("Operation now in progress")
                    || msg.contains("would block")
                {
                    return Err(NetError::Io(std::io::Error::from(std::io::ErrorKind::WouldBlock)));
                }
                Err(e.into())
            }
        }
    }

    pub fn send(&mut self, buf: &[u8]) -> NetResult<usize> {
        use std::os::unix::prelude::AsRawFd;
        use std::io::Write as _;
        // Use std::io::Write on the stream instead of nix::write for fd compatibility.
        match self.stream.write(buf) {
            Ok(n) => Ok(n),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("Resource temporarily unavailable")
                    || msg.contains("Operation now in progress")
                    || msg.contains("would block")
                {
                    return Err(NetError::Io(std::io::Error::from(std::io::ErrorKind::WouldBlock)));
                }
                Err(e.into())
            }
        }
    }

    pub fn send_packet(&mut self, packet: &Packet) -> NetResult<usize> {
        self.send(packet.buffer())
    }

    pub fn fd(&self) -> RawFd {
        self.fd
    }

    pub fn addr(&self) -> StdSocketAddr {
        self.addr
    }
}

impl Drop for TcpStream {
    fn drop(&mut self) {
        let _ = close(self.fd);
    }
}

fn parse_ip(addr: &str) -> NetResult<std::net::IpAddr> {
    if addr == "0.0.0.0" {
        return Ok(std::net::IpAddr::V4(std::net::Ipv4Addr::new(0, 0, 0, 0)));
    }
    addr.parse::<std::net::IpAddr>()
        .map_err(|_| NetError::AddressParse { addr: addr.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_ip_localhost() {
        let ip = parse_ip("127.0.0.1").unwrap();
        assert_eq!(ip, std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1)));
    }
    #[test]
    fn parse_ip_invalid() {
        assert!(parse_ip("not.an.ip").is_err());
    }
}
