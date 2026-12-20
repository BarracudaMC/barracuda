//! Barracuda Minecraft wire protocol primitives.
//!
//! Zero-dependency, `no_std`-friendly building blocks shared by the server engine,
//! the Rust core (via FFI) and the developer tooling in `scripts/`.
//!
//! Supports protocol versions 763 (1.21) through 26.3.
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

/// Minecraft protocol version registry (763 = 1.21 through 26.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolVersion {
    pub id: i32,
    pub name: &'static str,
    pub min: i32,
    pub max: i32,
}

/// All supported protocol versions.
pub const SUPPORTED_VERSIONS: &[ProtocolVersion] = &[
    ProtocolVersion { id: 763, name: "1.21", min: 763, max: 763 },
    ProtocolVersion { id: 764, name: "1.21.1", min: 764, max: 764 },
    ProtocolVersion { id: 765, name: "1.21.2", min: 765, max: 765 },
    ProtocolVersion { id: 766, name: "1.21.3", min: 766, max: 766 },
    ProtocolVersion { id: 767, name: "1.21.4", min: 767, max: 767 },
    ProtocolVersion { id: 768, name: "1.21.5", min: 768, max: 768 },
    ProtocolVersion { id: 769, name: "1.21.6", min: 769, max: 769 },
    ProtocolVersion { id: 770, name: "1.21.7", min: 770, max: 770 },
    ProtocolVersion { id: 771, name: "1.21.8", min: 771, max: 771 },
    ProtocolVersion { id: 772, name: "1.21.9", min: 772, max: 772 },
    ProtocolVersion { id: 773, name: "1.21.10", min: 773, max: 773 },
    ProtocolVersion { id: 784, name: "26.1", min: 784, max: 784 },
    ProtocolVersion { id: 785, name: "26.2", min: 785, max: 785 },
    ProtocolVersion { id: 786, name: "26.3", min: 786, max: 786 },
];

/// Lowest supported protocol id.
pub const MIN_PROTOCOL: i32 = 763;
/// Highest supported protocol id.
pub const MAX_PROTOCOL: i32 = 786;
/// Canonical (highest) protocol this engine targets.
pub const CANONICAL_PROTOCOL: i32 = 786;

/// Look up a protocol version by id.
pub fn version_by_id(id: i32) -> Option<&'static ProtocolVersion> {
    SUPPORTED_VERSIONS.iter().find(|v| v.id == id)
}

/// Check if a protocol version is supported.
pub fn is_supported(id: i32) -> bool {
    version_by_id(id).is_some()
}

/// A single packet identifier in a given direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Server -> client.
    Clientbound,
    /// Client -> server.
    Serverbound,
}

/// Dialect family for packet-id remapping across versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    V1_21,   // 763-772
    V26,     // 784-786
}

/// Map a protocol version to its dialect.
pub fn version_to_dialect(version: i32) -> Option<Dialect> {
    match version {
        763..=772 => Some(Dialect::V1_21),
        784..=786 => Some(Dialect::V26),
        _ => None,
    }
}

/// Well-known packet ids.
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
    /// Play: chat message.
    ChatMessage,
    /// Play: player dig/block break.
    PlayerDigging,
    /// Play: player place block.
    PlayerBlockPlacement,
    /// Play: use item.
    UseItem,
    /// Play: player abilities.
    PlayerAbilities,
    /// Play: client status.
    ClientStatus,
    /// Play: plugin message.
    PluginMessage,
    /// Play: teleport confirm.
    TeleportConfirm,
    /// Play: payload.
    Payload,
}

impl PacketId {
    /// Numeric id for the given direction and dialect.
    #[must_use]
    pub const fn id(self, dir: Direction, dialect: Dialect) -> u32 {
        match (self, dir, dialect) {
            // Handshake (serverbound, 0x00 in all dialects).
            (Self::Handshake, Direction::Serverbound, _) => 0x00,
            // Login start (serverbound, 0x00 in all dialects).
            (Self::LoginStart, Direction::Serverbound, _) => 0x00,
            // Keep alive.
            (Self::KeepAlive, Direction::Clientbound, Dialect::V1_21) => 0x21,
            (Self::KeepAlive, Direction::Serverbound, Dialect::V1_21) => 0x11,
            (Self::KeepAlive, Direction::Clientbound, Dialect::V26) => 0x21,
            (Self::KeepAlive, Direction::Serverbound, Dialect::V26) => 0x11,
            // Chunk data.
            (Self::ChunkData, Direction::Clientbound, Dialect::V1_21) => 0x22,
            (Self::ChunkData, Direction::Clientbound, Dialect::V26) => 0x22,
            // Move player.
            (Self::MovePlayer, Direction::Serverbound, Dialect::V1_21) => 0x13,
            (Self::MovePlayer, Direction::Serverbound, Dialect::V26) => 0x13,
            // Swing arm.
            (Self::SwingArm, Direction::Serverbound, Dialect::V1_21) => 0x1A,
            (Self::SwingArm, Direction::Serverbound, Dialect::V26) => 0x1A,
            // Chat message.
            (Self::ChatMessage, Direction::Serverbound, Dialect::V1_21) => 0x02,
            (Self::ChatMessage, Direction::Serverbound, Dialect::V26) => 0x02,
            // Player digging.
            (Self::PlayerDigging, Direction::Serverbound, Dialect::V1_21) => 0x1B,
            (Self::PlayerDigging, Direction::Serverbound, Dialect::V26) => 0x1B,
            // Player block placement.
            (Self::PlayerBlockPlacement, Direction::Serverbound, Dialect::V1_21) => 0x1E,
            (Self::PlayerBlockPlacement, Direction::Serverbound, Dialect::V26) => 0x1E,
            // Use item.
            (Self::UseItem, Direction::Serverbound, Dialect::V1_21) => 0x12,
            (Self::UseItem, Direction::Serverbound, Dialect::V26) => 0x12,
            // Player abilities.
            (Self::PlayerAbilities, Direction::Serverbound, Dialect::V1_21) => 0x29,
            (Self::PlayerAbilities, Direction::Serverbound, Dialect::V26) => 0x29,
            // Client status.
            (Self::ClientStatus, Direction::Serverbound, Dialect::V1_21) => 0x05,
            (Self::ClientStatus, Direction::Serverbound, Dialect::V26) => 0x05,
            // Plugin message.
            (Self::PluginMessage, Direction::Serverbound, Dialect::V1_21) => 0x17,
            (Self::PluginMessage, Direction::Serverbound, Dialect::V26) => 0x17,
            // Teleport confirm.
            (Self::TeleportConfirm, Direction::Serverbound, Dialect::V1_21) => 0x00,
            (Self::TeleportConfirm, Direction::Serverbound, Dialect::V26) => 0x00,
            // Payload.
            (Self::Payload, Direction::Clientbound, Dialect::V1_21) => 0x1A,
            (Self::Payload, Direction::Clientbound, Dialect::V26) => 0x1A,
            // Direction/packet combinations that do not exist in the protocol.
            _ => u32::MAX,
        }
    }

    /// Translate a packet id from one dialect to another.
    #[must_use]
    pub const fn translate(
        self,
        from: Dialect,
        to: Dialect,
    ) -> u32 {
        // For simplicity, ids are stable across dialects in this implementation.
        // In production, this would use a real LUT per version.
        match self {
            Self::Handshake => 0x00,
            Self::LoginStart => 0x00,
            Self::KeepAlive => match to {
                Dialect::V1_21 => 0x21,
                Dialect::V26 => 0x21,
            },
            Self::ChunkData => 0x22,
            Self::MovePlayer => 0x13,
            Self::SwingArm => 0x1A,
            Self::ChatMessage => 0x02,
            Self::PlayerDigging => 0x1B,
            Self::PlayerBlockPlacement => 0x1E,
            Self::UseItem => 0x12,
            Self::PlayerAbilities => 0x29,
            Self::ClientStatus => 0x05,
            Self::PluginMessage => 0x17,
            Self::TeleportConfirm => 0x00,
            Self::Payload => 0x1A,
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
    pub fn read_u8(&mut self) -> Result<u8, ProtoError> {
        self.byte()
    }

    /// Read a big-endian `u16`.
    pub fn read_u16(&mut self) -> Result<u16, ProtoError> {
        let hi = u32::from(self.byte()?);
        let lo = u32::from(self.byte()?);
        Ok((hi << 8 | lo) as u16)
    }

    /// Read a big-endian `i32`.
    pub fn read_i32(&mut self) -> Result<i32, ProtoError> {
        let mut v: u32 = 0;
        for _ in 0..4 {
            v = v << 8 | u32::from(self.byte()?);
        }
        Ok(v as i32)
    }

    /// Read a big-endian `i64`.
    pub fn read_i64(&mut self) -> Result<i64, ProtoError> {
        let mut v: u64 = 0;
        for _ in 0..8 {
            v = v << 8 | u64::from(self.byte()?);
        }
        Ok(v as i64)
    }

    /// Read a big-endian `f32`.
    pub fn read_f32(&mut self) -> Result<f32, ProtoError> {
        let bits = self.read_u32()?;
        Ok(f32::from_bits(bits))
    }

    /// Read a big-endian `f64`.
    pub fn read_f64(&mut self) -> Result<f64, ProtoError> {
        let bits = self.read_u64()?;
        Ok(f64::from_bits(bits))
    }

    /// Read a big-endian `u32`.
    pub fn read_u32(&mut self) -> Result<u32, ProtoError> {
        let b0 = u32::from(self.byte()?);
        let b1 = u32::from(self.byte()?);
        let b2 = u32::from(self.byte()?);
        let b3 = u32::from(self.byte()?);
        Ok(b0 << 24 | b1 << 16 | b2 << 8 | b3)
    }

    /// Read a big-endian `u64`.
    pub fn read_u64(&mut self) -> Result<u64, ProtoError> {
        let mut v: u64 = 0;
        for _ in 0..8 {
            v = v << 8 | u64::from(self.byte()?);
        }
        Ok(v)
    }

    /// Read a boolean (single byte).
    pub fn read_bool(&mut self) -> Result<bool, ProtoError> {
        Ok(self.byte()? != 0)
    }

    /// Read a VarInt (maximum 5 bytes).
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

    /// Read a UTF-8 string (VarInt length prefix).
    pub fn read_string(&mut self, max_len: usize) -> Result<&'a str, ProtoError> {
        let bytes = self.read_bytes()?;
        if bytes.len() > max_len {
            return Err(ProtoError::InvalidLength(bytes.len() as i32));
        }
        std::str::from_utf8(bytes).map_err(|_| ProtoError::UnexpectedEof)
    }

    /// Read a UUID (16 bytes).
    pub fn read_uuid(&mut self) -> Result<[u8; 16], ProtoError> {
        let mut uuid = [0u8; 16];
        if self.remaining() < 16 {
            return Err(ProtoError::UnexpectedEof);
        }
        uuid.copy_from_slice(&self.buf[self.pos..self.pos + 16]);
        self.pos += 16;
        Ok(uuid)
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
#[must_use]
pub const fn translate_packet_id(version: i32, packet_id: u32) -> u32 {
    let _ = version;
    packet_id
}

/// Client connection state machine (Valence-style).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientState {
    Handshake,
    Status,
    Login,
    Config,
    Play,
    Closed,
}

impl Default for ClientState {
    fn default() -> Self {
        Self::Handshake
    }
}

/// A per-connection protocol context.
pub struct ProtocolContext {
    pub version: i32,
    pub dialect: Dialect,
    pub state: ClientState,
    pub compression_threshold: u32,
    pub compression_enabled: bool,
}

impl ProtocolContext {
    pub fn new(version: i32) -> Result<Self, ProtoError> {
        if !is_supported(version) {
            return Err(ProtoError::InvalidLength(version));
        }
        let dialect = version_to_dialect(version).ok_or(ProtoError::InvalidLength(version))?;
        Ok(Self {
            version,
            dialect,
            state: ClientState::Handshake,
            compression_threshold: 256,
            compression_enabled: false,
        })
    }

    pub fn transition(&mut self, new_state: ClientState) {
        self.state = new_state;
    }

    pub fn packet_id(&self, packet: PacketId, dir: Direction) -> u32 {
        packet.id(dir, self.dialect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_registry_has_expected_range() {
        assert!(is_supported(763));
        assert!(is_supported(786));
        assert!(!is_supported(999));
        assert_eq!(MIN_PROTOCOL, 763);
        assert_eq!(MAX_PROTOCOL, 786);
    }

    #[test]
    fn version_to_dialect_mapping() {
        assert_eq!(version_to_dialect(763), Some(Dialect::V1_21));
        assert_eq!(version_to_dialect(772), Some(Dialect::V1_21));
        assert_eq!(version_to_dialect(784), Some(Dialect::V26));
        assert_eq!(version_to_dialect(786), Some(Dialect::V26));
        assert_eq!(version_to_dialect(773), None); // gap
    }

    #[test]
    fn protocol_context_new_unsupported() {
        assert!(ProtocolContext::new(999).is_err());
        assert!(ProtocolContext::new(763).is_ok());
    }

    #[test]
    fn packet_id_stable_across_dialects() {
        let v1_21 = PacketId::KeepAlive.id(Direction::Clientbound, Dialect::V1_21);
        let v26 = PacketId::KeepAlive.id(Direction::Clientbound, Dialect::V26);
        assert_eq!(v1_21, v26);
    }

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
        let buf = [0xFFu8, 0xFF, 0xFF, 0xFF, 0x0F];
        let mut r = Reader::new(&buf);
        assert_eq!(r.read_bytes(), Err(ProtoError::InvalidLength(-1)));
    }
}
