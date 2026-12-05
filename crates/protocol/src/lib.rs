#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

//! Barracuda Minecraft wire protocol primitives.
//!
//! Zero-dependency, `no_std`-friendly building blocks shared by the server engine,
//! the native C core (via FFI) and the developer tooling in `scripts/`.
//!
//! Everything here is total: malformed input yields an error, never a panic. This
//! is a hard requirement — a hostile client must not be able to crash the server.

/// Errors produced while decoding wire data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtoError {
    /// Ran out of bytes mid-read.
    UnexpectedEof,
    /// A VarInt exceeded the maximum of 5 bytes.
    VarIntTooLong,
    /// A length prefix was negative or absurdly large.
    InvalidLength(i32),
}

/// Minecraft protocol versions understood by this build, mapped to their names.
pub const PROTOCOL_1_21: i32 = 763;
/// Canonical (highest) protocol this engine targets.
pub const CANONICAL_PROTOCOL: i32 = 785;

/// A single packet identifier in a given direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Server -> client.
    Clientbound,
    /// Client -> server.
    Serverbound,
}

/// Well-known packet ids (protocol 763 / 1.21). Unknown ids are handled elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketId {
    /// Handshake.
    Handshake,
    /// Login start.
    LoginStart,
    /// Play: keep alive.
    KeepAlive,
    /// Play: chunk data.
    ChunkData,
    /// Play: player position.
    MovePlayer,
    /// Play: swing arm.
    SwingArm,
}

impl PacketId {
    /// Numeric id for the given direction.
    #[must_use]
    pub const fn id(self, dir: Direction) -> u32 {
        match (self, dir) {
            (Self::Handshake | Self::LoginStart, Direction::Serverbound) => 0x00,
            (Self::KeepAlive, Direction::Clientbound) => 0x21,
            (Self::KeepAlive, Direction::Serverbound) => 0x11,
            (Self::ChunkData, Direction::Clientbound) => 0x22,
            (Self::MovePlayer, Direction::Serverbound) => 0x13,
            (Self::SwingArm, Direction::Serverbound) => 0x1A,
            // Direction/packet combinations that do not exist in the protocol.
            _ => u32::MAX,
        }
    }
}

/// A cursor over a byte slice with total (non-panicking) reads.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    /// Create a reader over `buf`.
    #[must_use]
    pub const fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    /// Current read offset.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.pos
    }

    /// Remaining unread bytes.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    fn byte(&mut self) -> Result<u8, ProtoError> {
        let b = self
            .buf
            .get(self.pos)
            .copied()
            .ok_or(ProtoError::UnexpectedEof)?;
        self.pos += 1;
        Ok(b)
    }

    /// Read a single unsigned byte.
    ///
    /// # Errors
    ///
    /// Returns [`ProtoError::UnexpectedEof`] when no bytes remain.
    pub fn read_u8(&mut self) -> Result<u8, ProtoError> {
        self.byte()
    }

    /// Read a big-endian `u16`.
    ///
    /// # Errors
    ///
    /// Returns [`ProtoError::UnexpectedEof`] when fewer than two bytes remain.
    pub fn read_u16(&mut self) -> Result<u16, ProtoError> {
        let hi = u32::from(self.byte()?);
        let lo = u32::from(self.byte()?);
        Ok((hi << 8 | lo) as u16)
    }

    /// Read a big-endian `i32`.
    ///
    /// # Errors
    ///
    /// Returns [`ProtoError::UnexpectedEof`] when fewer than four bytes remain.
    pub fn read_i32(&mut self) -> Result<i32, ProtoError> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            v = v << 8 | u32::from(self.byte()?);
        }
        Ok(v as i32)
    }

    /// Read a VarInt (maximum 5 bytes).
    ///
    /// # Errors
    ///
    /// Returns [`ProtoError::UnexpectedEof`] or [`ProtoError::VarIntTooLong`].
    pub fn read_varint(&mut self) -> Result<i32, ProtoError> {
        let mut result: u32 = 0;
        for i in 0..5 {
            let b = self.byte()?;
            result |= u32::from(b & 0x7F) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(result as i32);
            }
        }
        Err(ProtoError::VarIntTooLong)
    }

    /// Read a VarInt length-prefixed byte slice.
    ///
    /// # Errors
    ///
    /// Returns [`ProtoError::InvalidLength`] for negative/oversized lengths, or
    /// [`ProtoError::UnexpectedEof`] when the payload is truncated.
    pub fn read_bytes(&mut self) -> Result<&'a [u8], ProtoError> {
        let len = self.read_varint()?;
        if len < 0 || len as usize > self.remaining() {
            return Err(ProtoError::InvalidLength(len));
        }
        let start = self.pos;
        self.pos += len as usize;
        self.buf
            .get(start..self.pos)
            .ok_or(ProtoError::UnexpectedEof)
    }
}

/// Append a VarInt to `out`.
pub fn write_varint(out: &mut Vec<u8>, value: i32) {
    let mut v = value as u32;
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

/// Translate an older protocol version to the canonical packet-id space.
///
/// The current engine uses an identity translation (packet ids are stable across
/// the supported 1.21.x range); the hook exists so newer versions can layer in a
/// real LUT without touching call sites.
#[must_use]
pub const fn translate_packet_id(version: i32, packet_id: u32) -> u32 {
    let _ = version;
    packet_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_roundtrip() {
        for v in [0, 1, 127, 128, 255, 25_565, i32::MAX] {
            let mut buf = Vec::new();
            write_varint(&mut buf, v);
            let mut r = Reader::new(&buf);
            assert_eq!(r.read_varint(), Ok(v));
        }
    }

    #[test]
    fn varint_too_long_is_error() {
        let buf = [0x80u8, 0x80, 0x80, 0x80, 0x80];
        let mut r = Reader::new(&buf);
        assert_eq!(r.read_varint(), Err(ProtoError::VarIntTooLong));
    }

    #[test]
    fn eof_is_not_a_panic() {
        let mut r = Reader::new(&[1u8]);
        assert_eq!(r.read_i32(), Err(ProtoError::UnexpectedEof));
    }

    #[test]
    fn negative_length_rejected() {
        // VarInt 0xFF 0xFF 0xFF 0xFF 0x0F == -1
        let buf = [0xFFu8, 0xFF, 0xFF, 0xFF, 0x0F];
        let mut r = Reader::new(&buf);
        assert_eq!(r.read_bytes(), Err(ProtoError::InvalidLength(-1)));
    }
}
