/*
 * Barracuda Engine - Live TCP Server
 * End-to-end vanilla protocol: accept -> handshake -> status/login -> config
 * -> play (join_game + chunk_data + keep-alive). One thread per connection,
 * bounds-checked reads (no panic on malformed input). Drives the real engine.
 */

#![allow(missing_docs)]

use crate::gamemode::GamemodeManager;
use crate::protocol::{
    chunk_data, config_packets, keep_alive, login_success, parse_handshake, status_response,
    ConnState, PlaySession, Reader, Writer,
};
use crate::worldgen;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

/// Serialize a chunk section to the BCCH binary format (palette + packed).
///
/// Palette lookup is O(1) via a hash map, so a 4096-block section serializes in
/// linear time. At 1500 players this is called once per chunk (see `ChunkCache`),
/// not once per player.
pub fn serialize_chunk(blocks: &[u16], size: i32) -> Vec<u8> {
    let mut index: std::collections::HashMap<u16, u16> = std::collections::HashMap::new();
    let mut palette: Vec<u16> = Vec::new();
    for &b in blocks {
        if !index.contains_key(&b) {
            let id = palette.len() as u16;
            index.insert(b, id);
            palette.push(b);
        }
    }
    if palette.is_empty() {
        palette.push(0);
    }
    let bits = {
        let mut b = 1;
        while (1usize << b) < palette.len() && b < 8 {
            b += 1;
        }
        b
    };
    let total_bits = blocks.len() * bits;
    let mut out = Vec::with_capacity(16 + palette.len() * 2 + (total_bits + 7) / 8);
    out.extend_from_slice(&0x42434843u32.to_be_bytes()); /* "BCCH" */
    out.extend_from_slice(&size.to_be_bytes());
    out.extend_from_slice(&(palette.len().min(u16::MAX as usize) as u16).to_be_bytes());
    for &p in &palette {
        out.extend_from_slice(&p.to_be_bytes());
    }
    out.push(bits as u8);
    /* pack indices LSB-first */
    let mut data = vec![0u8; (total_bits + 7) / 8];
    let mut bitpos = 0usize;
    for &b in blocks {
        let idx = index.get(&b).copied().unwrap_or(0) as usize;
        for k in 0..bits {
            if (idx >> k) & 1 == 1 {
                let byte = bitpos >> 3;
                let bit = bitpos & 7;
                if let Some(slot) = data.get_mut(byte) {
                    *slot |= 1 << bit;
                }
            }
            bitpos += 1;
        }
    }
    out.extend_from_slice(&data);
    out
}

/// Shared, bounded cache of serialized chunk blobs.
///
/// A chunk is serialized once and the same `Arc<Vec<u8>>` is written to every
/// player, so 1500 players cost one encode per chunk instead of 1500. The cache
/// is capped to stay inside the 2 GB budget; it is cleared wholesale when full
/// (cheap, and chunks are re-generated deterministically).
pub struct ChunkCache {
    map: std::sync::Mutex<std::collections::HashMap<(i32, i32), Arc<Vec<u8>>>>,
    cap: usize,
}

impl ChunkCache {
    /// Create a cache holding at most `cap` chunk blobs.
    pub fn new(cap: usize) -> Self {
        Self {
            map: std::sync::Mutex::new(std::collections::HashMap::new()),
            cap: cap.max(1),
        }
    }

    /// Return the serialized blob for `(cx,cz)`, building it on first use.
    pub fn get_or_build(&self, cx: i32, cz: i32) -> Arc<Vec<u8>> {
        let key = (cx, cz);
        if let Some(v) = self
            .map
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&key)
            .cloned()
        {
            return v;
        }
        let sec = worldgen::generate_section(cx, cz, 42);
        let blob = Arc::new(serialize_chunk(&sec.blocks, 16));
        let mut m = self
            .map
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if m.len() >= self.cap {
            m.clear();
        }
        m.insert(key, blob.clone());
        blob
    }
}

/// Read a length-prefixed packet frame (varint length + payload). Bounds-checked.
/// When `compression` is set, the payload is `[varint uncompressed_len][data]`
/// (uncompressed_len == 0 means data is raw).
#[allow(dead_code)]
fn read_frame(stream: &mut TcpStream, compression: u32) -> Option<Vec<u8>> {
    let mut len_buf = [0u8; 5];
    let mut len = 0usize;
    let mut n = 0;
    loop {
        let b = stream.read(len_buf.get_mut(n..n + 1)?).ok()?;
        if b == 0 {
            return None;
        }
        let byte = len_buf.get(n).copied()?;
        len |= ((byte & 0x7F) as usize) << (7 * n);
        n += 1;
        let last = len_buf.get(n - 1).copied()?;
        if last & 0x80 == 0 || n >= 5 {
            break;
        }
    }
    if len > 2 * 1024 * 1024 {
        return None; /* absurd length -> drop */
    }
    let mut payload = vec![0u8; len];
    stream.read_exact(&mut payload).ok()?;
    if compression == 0 {
        return Some(payload);
    }
    /* Compressed frame: leading varint = uncompressed length (0 = raw). */
    let mut r = Reader::new(&payload);
    let raw_len = r.read_varint()?;
    if raw_len == 0 {
        return Some(payload.get(r.position()..)?.to_vec());
    }
    let compressed = payload.get(r.position()..)?;
    let mut out = Vec::with_capacity(raw_len as usize);
    flate2::read::ZlibDecoder::new(compressed)
        .read_to_end(&mut out)
        .ok()?;
    Some(out)
}

/// Write a length-prefixed packet frame, compressing when beneficial.
#[allow(dead_code)]
fn write_frame(stream: &mut TcpStream, payload: &[u8], compression: u32) -> std::io::Result<()> {
    let body: Vec<u8> = if compression > 0 && payload.len() >= compression as usize {
        use std::io::Write as _;
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(payload)?;
        let compressed = enc.finish()?;
        let mut w = Writer::new();
        w.write_varint(payload.len() as u32); /* uncompressed length */
        w.write_bytes(&compressed);
        w.buf
    } else {
        payload.to_vec()
    };
    let mut w = Writer::new();
    w.write_varint(body.len() as u32);
    stream.write_all(&w.buf)?;
    stream.write_all(&body)?;
    stream.flush()
}

/// Handle one connection through the full state machine.
fn handle_conn(
    mut stream: TcpStream,
    motd: &str,
    max_players: u32,
    cache: &ChunkCache,
    compression: u32,
    modes: &GamemodeManager,
) {
    let _ = stream.set_nodelay(true);
    let mut state = ConnState::Handshake;
    let mut session = PlaySession::new(0, modes.default_mode().id);
    let mut entity_counter = 0i32;
    let mut config_sent = false;
    let mut compression_enabled = 0u32;

    loop {
        let frame = match read_frame(&mut stream, compression_enabled) {
            Some(f) => f,
            None => return, /* client closed */
        };
        let mut r = Reader::new(&frame);
        let _id = match r.read_varint() {
            Some(v) => v,
            None => continue,
        };

        match state {
            ConnState::Handshake => {
                let hs = match parse_handshake(&frame) {
                    Some(h) => h,
                    None => return,
                };
                state = crate::protocol::next_state(hs.next_state);
            }
            ConnState::Status => {
                let resp = status_response(motd, max_players, 1, 763);
                if write_frame(&mut stream, &resp, 0).is_err() {
                    return;
                }
                /* status ping then close */
                let _ = read_frame(&mut stream, 0);
                return;
            }
            ConnState::Login => {
                /* login start: read username */
                let username = r.read_string().unwrap_or_else(|| "player".into());
                let mut uuid = [0u8; 16];
                /* deterministic uuid from name hash */
                let h = {
                    let mut h = 1469598103934665603u64;
                    for b in username.bytes() {
                        h ^= b as u64;
                        h = h.wrapping_mul(1099511628211);
                    }
                    h
                };
                uuid[..8].copy_from_slice(&h.to_be_bytes());
                uuid[8..].copy_from_slice(&(h.rotate_left(32)).to_be_bytes());
                /* Enable compression first (client then compresses its frames). */
                if compression > 0 {
                    let sc = crate::protocol::set_compression(compression);
                    if write_frame(&mut stream, &sc, 0).is_err() {
                        return;
                    }
                    compression_enabled = compression;
                }
                let ls = login_success(&uuid, &username);
                if write_frame(&mut stream, &ls, compression_enabled).is_err() {
                    return;
                }
                /* login success -> configuration (client acks, then config) */
                entity_counter += 1;
                let gm = modes.default_mode().id;
                session = PlaySession::new(entity_counter, gm);
                state = ConnState::Config;
            }
            ConnState::Config => {
                /* Serverbound config packets we care about are id 0x03:
                 * Login Acknowledged (first) and Acknowledge Finish (second).
                 * Ignore anything else (client info, brand, known packs). */
                if _id != 0x03 {
                    continue;
                }
                if !config_sent {
                    /* Login Acknowledged -> send registries + finish. */
                    for p in config_packets() {
                        if write_frame(&mut stream, &p, compression_enabled).is_err() {
                            return;
                        }
                    }
                    config_sent = true;
                } else {
                    /* Acknowledge Finish Configuration -> play. */
                    state = ConnState::Play;
                    for p in session.join_packets(motd, max_players) {
                        if write_frame(&mut stream, &p, compression_enabled).is_err() {
                            return;
                        }
                    }
                    for cz in -1..=1 {
                        for cx in -1..=1 {
                            let blob = cache.get_or_build(cx, cz);
                            let cd = chunk_data(cx, cz, &blob);
                            if write_frame(&mut stream, &cd, compression_enabled).is_err() {
                                return;
                            }
                            session.chunks_sent += 1;
                        }
                    }
                }
            }
            ConnState::Play => {
                /* keep-alive on any client packet, with a fresh id each time */
                session.keep_alive_id = session.keep_alive_id.wrapping_add(1);
                let ka = keep_alive(session.keep_alive_id);
                let _ = write_frame(&mut stream, &ka, compression_enabled);
            }
        }
    }
}

/// The live server.
pub struct Server {
    bind: String,
    motd: String,
    max_players: u32,
    chunk_cache: usize,
    stop: Arc<AtomicBool>,
    compression: u32,
    modes: GamemodeManager,
}

impl Server {
    /// Create a server bound to `bind`.
    pub fn new(
        bind: &str,
        motd: &str,
        max_players: u32,
        chunk_cache: usize,
        stop: Arc<AtomicBool>,
    ) -> Self {
        Self {
            bind: bind.to_string(),
            motd: motd.to_string(),
            max_players,
            chunk_cache,
            stop,
            compression: 0,
            modes: GamemodeManager::with_defaults(),
        }
    }

    /// Enable packet compression (frames >= N bytes). 0 disables.
    pub fn with_compression(mut self, threshold: u32) -> Self {
        self.compression = threshold;
        self
    }

    /// Enable the multi-gamemode network with a default mode name.
    pub fn with_gamemodes(mut self, default_mode: &str) -> Self {
        self.modes.set_default(default_mode);
        self
    }

    /// Run the async accept loop until stop is set (tokio runtime, one task
    /// per connection). Blocks the calling thread until shutdown.
    pub fn run(&self) -> std::io::Result<()> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(self.worker_threads())
            .enable_all()
            .build()?;
        rt.block_on(async move {
            let listener = tokio::net::TcpListener::bind(&self.bind).await?;
            println!("[barracuda] listening on {}", self.bind);
            let cache = Arc::new(ChunkCache::new(self.chunk_cache));
            let modes = Arc::new(self.modes.clone());
            let stop = Arc::clone(&self.stop);
            crate::net::serve(
                listener,
                self.motd.clone(),
                self.max_players,
                cache,
                self.compression,
                modes,
                stop,
            )
            .await
        })
    }

    fn worker_threads(&self) -> usize {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        cores.clamp(1, 4)
    }
}

    #[cfg(test)]
    mod tests {
        use super::*;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        async fn read_login(stream: &mut tokio::net::TcpStream) -> Result<Vec<u8>, ()> {
            // read frame: varint length + payload
            let mut len_buf = [0u8; 5];
            let mut len = 0usize;
            let mut n = 0;
            loop {
                let b = stream.read(&mut len_buf[n..n + 1]).await.map_err(|_| ())?;
                if b == 0 {
                    return Err(());
                }
                let byte = len_buf[n];
                len |= ((byte & 0x7F) as usize) << (7 * n);
                n += 1;
                if byte & 0x80 == 0 || n >= 5 {
                    break;
                }
            }
            let mut payload = vec![0u8; len];
            stream.read_exact(&mut payload).await.map_err(|_| ())?;
            Ok(payload)
        }

    #[test]
    fn serialize_roundtrip_header() {
        let blocks = vec![1u16; 4096];
        let blob = serialize_chunk(&blocks, 16);
        assert_eq!(&blob[0..4], &0x42434843u32.to_be_bytes());
        assert_eq!(&blob[4..8], &16i32.to_be_bytes());
    }

    #[test]
    fn serialize_palette() {
        let mut blocks = vec![0u16; 4096];
        blocks[0] = 1;
        blocks[1] = 8;
        let blob = serialize_chunk(&blocks, 16);
        /* palette_len at offset 8..10 */
        let plen = u16::from_be_bytes([blob[8], blob[9]]);
        assert!(plen >= 2);
    }

    #[tokio::test]
    async fn full_join_flow() {
        use tokio::net::TcpStream;
        use tokio::time::timeout;

        let stop = Arc::new(AtomicBool::new(false));
        let cache = Arc::new(ChunkCache::new(16));
        let modes = Arc::new(GamemodeManager::with_defaults());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(crate::net::serve(
            listener,
            "test".into(),
            100,
            cache,
            0,
            modes,
            stop,
        ));

        let mut stream = TcpStream::connect(addr).await.unwrap();
        // handshake (0x00, proto 763, addr localhost, port 25565, next=login)
        let mut hs = Writer::new();
        hs.write_varint(0x00);
        hs.write_varint(763);
        hs.write_string("localhost");
        hs.buf.extend_from_slice(&25565u16.to_be_bytes());
        hs.write_varint(2);
        stream.write_all(&hs.buf).await.unwrap();
        // login start (0x00 in login state)
        let mut ls = Writer::new();
        ls.write_varint(0x00);
        ls.write_string("player");
        stream.write_all(&ls.buf).await.unwrap();

        let payload = read_login(&mut stream).await.unwrap();
        let mut r = Reader::new(&payload);
        assert_eq!(r.read_varint(), Some(0x02)); // login success
        for _ in 0..16 {
            r.read_u8().unwrap(); // uuid bytes
        }
        let _name = r.read_string().unwrap();
        assert_eq!(r.remaining(), 0);
    }
}
