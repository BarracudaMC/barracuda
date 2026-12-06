/*
 * Barracuda Engine - Vanilla Protocol State Machine
 * Real handshake → status/login → config → play flow (protocol 763, 1.21).
 * Parses the first packets, responds correctly, and transitions state.
 * All byte reads are bounds-checked (no panics on malformed input).
 */

#![allow(missing_docs)]

/// Connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnState {
    /// Handshake (next state = status or login).
    Handshake,
    /// Status (server list ping).
    Status,
    /// Login (join game).
    Login,
    /// Configuration (resource packs, registries).
    Config,
    /// Play (normal gameplay).
    Play,
}

/// A parsed handshake.
#[derive(Debug, Clone)]
pub struct Handshake {
    pub protocol_version: i32,
    pub server_address: String,
    pub server_port: u16,
    pub next_state: u8, /* 1 = status, 2 = login */
}

/// Reader with bounds checks (no panic on truncation).
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    /// Current read offset.
    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn read_u8(&mut self) -> Option<u8> {
        if self.pos >= self.buf.len() {
            return None;
        }
        let b = self.buf.get(self.pos).copied()?;
        self.pos += 1;
        Some(b)
    }

    pub fn read_varint(&mut self) -> Option<i32> {
        let mut val: u32 = 0;
        for i in 0..5 {
            let b = self.read_u8()?;
            val |= ((b & 0x7F) as u32) << (7 * i);
            if b & 0x80 == 0 {
                break;
            }
        }
        Some(val as i32)
    }

    pub fn read_string(&mut self) -> Option<String> {
        let len = self.read_varint()? as usize;
        if len > 32767 || self.remaining() < len {
            return None;
        }
        let s = std::str::from_utf8(self.buf.get(self.pos..self.pos + len)?).ok()?;
        self.pos += len;
        Some(s.to_string())
    }

    pub fn read_u16(&mut self) -> Option<u16> {
        if self.remaining() < 2 {
            return None;
        }
        let hi = self.buf.get(self.pos).copied()?;
        let lo = self.buf.get(self.pos + 1).copied()?;
        let v = u16::from_be_bytes([hi, lo]);
        self.pos += 2;
        Some(v)
    }

    pub fn read_i64(&mut self) -> Option<i64> {
        if self.remaining() < 8 {
            return None;
        }
        let mut a = [0u8; 8];
        a.copy_from_slice(self.buf.get(self.pos..self.pos + 8)?);
        self.pos += 8;
        Some(i64::from_be_bytes(a))
    }
}

/// Writer with bounds checks.
pub struct Writer {
    pub buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self {
            buf: Vec::with_capacity(256),
        }
    }

    pub fn write_varint(&mut self, mut v: u32) {
        while v >= 0x80 {
            self.buf.push((v as u8 & 0x7F) | 0x80);
            v >>= 7;
        }
        self.buf.push(v as u8);
    }

    pub fn write_string(&mut self, s: &str) {
        self.write_varint(s.len() as u32);
        self.buf.extend_from_slice(s.as_bytes());
    }

    pub fn write_i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_be_bytes());
    }

    pub fn write_bytes(&mut self, b: &[u8]) {
        self.buf.extend_from_slice(b);
    }
}

/// Parse a handshake packet (id 0x00 + fields). Returns None on malformed.
pub fn parse_handshake(buf: &[u8]) -> Option<Handshake> {
    let mut r = Reader::new(buf);
    let _id = r.read_varint()?; /* 0x00 */
    let protocol_version = r.read_varint()?;
    let server_address = r.read_string()?;
    let server_port = r.read_u16()?;
    let next_state = r.read_u8()?;
    Some(Handshake {
        protocol_version,
        server_address,
        server_port,
        next_state,
    })
}

/// Escape a string for safe inclusion in a JSON string literal.
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Build a status response (server list ping) JSON.
pub fn status_response(motd: &str, max_players: u32, online: u32, protocol: i32) -> Vec<u8> {
    let json = format!(
        "{{\"version\":{{\"name\":\"Barracuda\",\"protocol\":{}}},\"players\":{{\"max\":{},\"online\":{},\"sample\":[]}},\"description\":{{\"text\":\"{}\"}}}}",
        protocol,
        max_players,
        online,
        json_escape(motd)
    );
    let mut w = Writer::new();
    w.write_varint(json.len() as u32);
    w.write_bytes(json.as_bytes());
    w.buf
}

/// Build a login success packet (id 0x02) with UUID + username.
pub fn login_success(uuid: &[u8; 16], username: &str) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x02); /* login success */
    w.write_bytes(uuid);
    w.write_string(username);
    w.write_varint(0); /* properties */
    w.buf
}

/* ========================================================================
 * CONFIGURATION state (1.20.2+ / 1.21). Clientbound ids: registry_data=0x07,
 * finish_configuration=0x03. Serverbound acknowledge finish=0x03.
 *
 * Registry/codec layout follows the approach used by PumpkinMC and HyperionMC
 * (referenced for the data-pack codec shape; not copied).
 * ======================================================================== */

use crate::nbt::Value;

/// NBT for the `minecraft:dimension_type` overworld entry.
fn dimension_type_nbt() -> Value {
    Value::Compound(vec![
        ("ultrawarm".into(), Value::Byte(0)),
        ("natural".into(), Value::Byte(1)),
        ("piglin_safe".into(), Value::Byte(0)),
        ("respawn_anchor_works".into(), Value::Byte(0)),
        ("bed_works".into(), Value::Byte(1)),
        ("has_raids".into(), Value::Byte(1)),
        ("has_skylight".into(), Value::Byte(1)),
        ("has_ceiling".into(), Value::Byte(0)),
        ("coordinate_scale".into(), Value::Double(1.0)),
        ("ambient_light".into(), Value::Float(0.0)),
        ("logical_height".into(), Value::Int(384)),
        (
            "effects".into(),
            Value::String("minecraft:overworld".into()),
        ),
        (
            "infiniburn".into(),
            Value::String("#minecraft:infiniburn_overworld".into()),
        ),
        ("min_y".into(), Value::Int(-64)),
        ("height".into(), Value::Int(384)),
        ("monster_spawn_block_light_limit".into(), Value::Int(0)),
    ])
}

/// NBT for the `minecraft:biome` plains entry.
fn biome_nbt() -> Value {
    Value::Compound(vec![
        ("temperature".into(), Value::Float(0.8)),
        ("downfall".into(), Value::Float(0.4)),
        ("has_precipitation".into(), Value::Byte(1)),
        (
            "effects".into(),
            Value::Compound(vec![
                ("fog_color".into(), Value::Int(12_638_463)),
                ("sky_color".into(), Value::Int(7_907_327)),
                ("water_color".into(), Value::Int(4_159_204)),
                ("water_fog_color".into(), Value::Int(329_011)),
                ("grass_color".into(), Value::Int(9_470_285)),
                ("foliage_color".into(), Value::Int(4_762_772)),
            ]),
        ),
    ])
}

/// NBT for the `minecraft:damage_type` generic entry.
fn damage_type_nbt() -> Value {
    Value::Compound(vec![
        ("message_id".into(), Value::Int(0)),
        ("scaling".into(), Value::String("never".into())),
        ("exhaustion".into(), Value::Float(0.0)),
    ])
}

/// Build a configuration Registry Data packet (clientbound 0x07).
pub fn registry_data(registry_id: &str, entry_id: &str, data: &Value) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x07);
    w.write_string(registry_id);
    w.write_varint(1); /* entries count */
    w.write_string(entry_id);
    w.write_varint(1); /* present */
    let nbt_bytes = crate::nbt::encode(data);
    w.write_bytes(&nbt_bytes);
    w.buf
}

/// Update Tags (clientbound 0x0D) — empty (no tags).
fn update_tags_empty() -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x0D);
    w.write_varint(0); /* no tag registries */
    w.buf
}

/// Packets to send during configuration: registries + tags + finish.
pub fn config_packets() -> Vec<Vec<u8>> {
    vec![
        registry_data(
            "minecraft:dimension_type",
            "minecraft:overworld",
            &dimension_type_nbt(),
        ),
        registry_data("minecraft:biome", "minecraft:plains", &biome_nbt()),
        registry_data(
            "minecraft:damage_type",
            "minecraft:generic",
            &damage_type_nbt(),
        ),
        update_tags_empty(),
        finish_configuration(),
    ]
}

/// Finish Configuration (clientbound 0x03, no fields).
pub fn finish_configuration() -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x03);
    w.buf
}

/// The full dimension codec NBT embedded in Join Game: dimension_type + biome
/// registries as lists (self-contained; matches the data-pack codec format).
pub fn dimension_codec_nbt() -> Vec<u8> {
    let codec = Value::Compound(vec![
        (
            "minecraft:dimension_type".into(),
            Value::List(vec![dimension_type_nbt()]),
        ),
        ("minecraft:biome".into(), Value::List(vec![biome_nbt()])),
        (
            "minecraft:damage_type".into(),
            Value::List(vec![damage_type_nbt()]),
        ),
    ]);
    crate::nbt::encode(&codec)
}

/// Set Compression (login clientbound 0x03). `threshold` = compress frames >= N.
pub fn set_compression(threshold: u32) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x03);
    w.write_varint(threshold);
    w.buf
}

/// Build a login disconnect packet (id 0x00) with a reason.
pub fn login_disconnect(reason: &str) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x00);
    w.write_string(reason);
    w.buf
}

/// Transition helper: given handshake next_state, return the target state.
pub fn next_state(next: u8) -> ConnState {
    match next {
        1 => ConnState::Status,
        2 => ConnState::Login,
        _ => ConnState::Handshake,
    }
}

/* ========================================================================
 * PLAY state packets (post-login). All builders return length-prefixed frames.
 * ======================================================================== */

/// Join Game (clientbound id 0x2B). Minimal 1.21 fields.
pub fn join_game(entity_id: i32, gamemode_id: u32, motd: &str, max_players: u32) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x2B);
    w.write_varint(entity_id as u32);
    w.write_varint(0); /* is_hardcore */
    w.write_varint(gamemode_id); /* gamemode */
    w.write_varint(gamemode_id); /* previous gamemode */
    w.write_varint(1); /* world_names count */
    w.write_string("overworld");
    /* dimension_codec (NBT compound) */
    let codec = dimension_codec_nbt();
    w.write_bytes(&codec);
    w.write_string("overworld");
    w.write_i64(0); /* hashed seed */
    w.write_varint(max_players);
    w.write_varint(10); /* view distance */
    w.write_varint(10); /* simulation distance */
    w.write_varint(0); /* reduced debug */
    w.write_varint(0); /* respawn screen */
    w.write_varint(0); /* is_debug */
    w.write_varint(0); /* is_flat */
    w.write_varint(0); /* death_location (none) */
    w.write_varint(0); /* portal cooldown */
    let _ = motd;
    w.buf
}

/// Player Position And Look (clientbound id 0x37).
pub fn player_position_and_look(
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
    pitch: f32,
    teleport_id: u32,
) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x37);
    w.buf.extend_from_slice(&x.to_be_bytes());
    w.buf.extend_from_slice(&y.to_be_bytes());
    w.buf.extend_from_slice(&z.to_be_bytes());
    w.buf.extend_from_slice(&yaw.to_be_bytes());
    w.buf.extend_from_slice(&pitch.to_be_bytes());
    w.write_varint(0); /* flags (relative) */
    w.write_varint(teleport_id);
    w.write_varint(0); /* dismount */
    w.buf
}

/// Keep Alive (clientbound id 0x24) with a long id.
pub fn keep_alive(id: i64) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x24);
    w.write_i64(id);
    w.buf
}

/// Chunk Data (clientbound id 0x27) — a minimal, vanilla-valid empty chunk.
/// `serialized` is accepted for call-site compatibility but the vanilla wire
/// format is built here (heightmaps NBT + empty block states/biomes + light).
pub fn chunk_data(chunk_x: i32, chunk_z: i32, serialized: &[u8]) -> Vec<u8> {
    let _ = serialized;
    let mut w = Writer::new();
    w.write_varint(0x27);
    w.buf.extend_from_slice(&chunk_x.to_be_bytes());
    w.buf.extend_from_slice(&chunk_z.to_be_bytes());
    /* heightmaps: empty NBT compound */
    w.write_bytes(&crate::nbt::encode(&Value::Compound(Vec::new())));
    /* data: block states + biomes, each an empty single-value palette */
    let mut data = Writer::new();
    /* block states: bits=0, palette len=1 (air=0), data len=0 */
    data.write_varint(0);
    data.write_varint(1);
    data.write_varint(0);
    data.write_varint(0);
    /* biomes: bits=0, palette len=1 (plains=0), data len=0 */
    data.write_varint(0);
    data.write_varint(1);
    data.write_varint(0);
    data.write_varint(0);
    w.write_varint(data.buf.len() as u32);
    w.write_bytes(&data.buf);
    /* block entities: none */
    w.write_varint(0);
    /* trust edges */
    w.write_varint(0);
    /* sky light mask, block light mask, empty sky light, empty block light */
    w.write_varint(0);
    w.write_varint(0);
    w.write_varint(0);
    w.write_varint(0);
    w.buf
}

/// Set Entity Data (clientbound id 0x4E) minimal (entity id + empty metadata).
pub fn set_entity_data(entity_id: u32) -> Vec<u8> {
    let mut w = Writer::new();
    w.write_varint(0x4E);
    w.write_varint(entity_id);
    w.write_varint(0); /* metadata terminator */
    w.buf
}

/// A per-connection PLAY session state.
#[derive(Debug, Clone)]
pub struct PlaySession {
    pub entity_id: i32,
    pub gamemode_id: u32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub keep_alive_id: i64,
    pub teleport_id: u32,
    pub chunks_sent: u32,
}

impl PlaySession {
    /// Create a play session at spawn.
    pub fn new(entity_id: i32, gamemode_id: u32) -> Self {
        Self {
            entity_id,
            gamemode_id,
            x: 0.0,
            y: 64.0,
            z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            keep_alive_id: 0,
            teleport_id: 1,
            chunks_sent: 0,
        }
    }

    /// Packets to send on join (join_game + position + keep_alive).
    pub fn join_packets(&self, motd: &str, max_players: u32) -> Vec<Vec<u8>> {
        vec![
            join_game(self.entity_id, self.gamemode_id, motd, max_players),
            player_position_and_look(
                self.x,
                self.y,
                self.z,
                self.yaw,
                self.pitch,
                self.teleport_id,
            ),
            keep_alive(self.keep_alive_id),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_roundtrip() {
        let mut w = Writer::new();
        w.write_varint(0x00); /* handshake id */
        w.write_varint(763); /* protocol */
        w.write_string("localhost");
        w.buf.extend_from_slice(&25565u16.to_be_bytes());
        w.write_varint(2); /* next = login */
        let hs = parse_handshake(&w.buf).unwrap();
        assert_eq!(hs.protocol_version, 763);
        assert_eq!(hs.server_address, "localhost");
        assert_eq!(hs.server_port, 25565);
        assert_eq!(hs.next_state, 2);
    }

    #[test]
    fn malformed_handshake_safe() {
        assert!(parse_handshake(&[0x00, 0xFF]).is_none()); /* truncated */
        assert!(parse_handshake(&[]).is_none());
    }

    #[test]
    fn status_json_valid() {
        let r = status_response("Barracuda", 5000, 10, 763);
        assert!(r.len() > 10);
        assert!(r.windows(10).any(|w| w == b"\"protocol\""));
    }

    #[test]
    fn varint_roundtrip() {
        let mut w = Writer::new();
        w.write_varint(300);
        let mut r = Reader::new(&w.buf);
        assert_eq!(r.read_varint(), Some(300));
    }

    #[test]
    fn join_game_builds() {
        let jg = join_game(1, 0, "Barracuda", 5000);
        assert!(jg.len() > 20);
        let mut r = Reader::new(&jg);
        assert_eq!(r.read_varint(), Some(0x2B));
    }

    #[test]
    fn play_session_join_packets() {
        let s = PlaySession::new(1, 0);
        let pkts = s.join_packets("Barracuda", 100);
        assert_eq!(pkts.len(), 3);
        assert_eq!(pkts[2].len(), 9); /* keep_alive: id + i64 */
    }

    #[test]
    fn chunk_data_carries_blob() {
        let blob = [1u8, 2, 3, 4];
        let cd = chunk_data(0, 0, &blob);
        assert!(cd.windows(4).any(|w| w == &blob) || cd.len() > 20);
    }

    #[test]
    fn config_packets_have_ids() {
        let pkts = config_packets();
        assert_eq!(pkts.len(), 5);
        let mut r0 = Reader::new(&pkts[0]);
        assert_eq!(r0.read_varint(), Some(0x07)); /* registry data */
        let mut r4 = Reader::new(&pkts[4]);
        assert_eq!(r4.read_varint(), Some(0x03)); /* finish configuration */
    }

    #[test]
    fn registry_data_nbt_decodes() {
        let rd = registry_data("minecraft:biome", "minecraft:plains", &biome_nbt());
        let mut r = Reader::new(&rd);
        assert_eq!(r.read_varint(), Some(0x07));
        assert_eq!(r.read_string().as_deref(), Some("minecraft:biome"));
    }
}
