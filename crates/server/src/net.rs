/*
 * Barracuda Engine - Async network (tokio).
 *
 * One tokio task per connection (not OS thread). Reuses the protocol packet
 * builders; async frame read/write with optional zlib compression and
 * backpressure-friendly bounded writes. Scales to thousands of connections.
 */

#![allow(missing_docs)]

use crate::gamemode::GamemodeManager;
use crate::protocol::{
    chunk_data, config_packets, keep_alive, login_success, parse_handshake, status_response,
    ConnState, PlaySession, Reader, Writer,
};
use crate::server::ChunkCache;
use std::io;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

async fn read_frame(stream: &mut TcpStream, compression: u32) -> Option<Vec<u8>> {
    let mut len_buf = [0u8; 5];
    let mut len = 0usize;
    let mut n = 0;
    loop {
        let b = stream.read(&mut len_buf[n..n + 1]).await.ok()?;
        if b == 0 {
            return None;
        }
        let byte = len_buf[n];
        len |= ((byte & 0x7F) as usize) << (7 * n);
        n += 1;
        if byte & 0x80 == 0 || n >= 5 {
            break;
        }
    }
    if len > 2 * 1024 * 1024 {
        return None;
    }
    let mut payload = vec![0u8; len];
    stream.read_exact(&mut payload).await.ok()?;
    if compression == 0 {
        return Some(payload);
    }
    let mut r = Reader::new(&payload);
    let raw_len = r.read_varint()?;
    let pos = r.position();
    if raw_len == 0 {
        return Some(payload.get(pos..)?.to_vec());
    }
    let compressed = payload.get(pos..)?;
    let mut out = Vec::with_capacity(raw_len as usize);
    flate2::read::ZlibDecoder::new(compressed)
        .read_to_end(&mut out)
        .ok()?;
    Some(out)
}

async fn write_frame(stream: &mut TcpStream, payload: &[u8], compression: u32) -> io::Result<()> {
    let body: Vec<u8> = if compression > 0 && payload.len() >= compression as usize {
        use std::io::Write as _;
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        enc.write_all(payload)?;
        let compressed = enc.finish()?;
        let mut w = Writer::new();
        w.write_varint(payload.len() as u32);
        w.write_bytes(&compressed);
        w.buf
    } else {
        payload.to_vec()
    };
    let mut w = Writer::new();
    w.write_varint(body.len() as u32);
    stream.write_all(&w.buf).await?;
    stream.write_all(&body).await?;
    stream.flush().await
}

async fn handle_conn(
    mut stream: TcpStream,
    motd: String,
    max_players: u32,
    cache: Arc<ChunkCache>,
    compression: u32,
    modes: Arc<GamemodeManager>,
) {
    let _ = stream.set_nodelay(true);
    let mut state = ConnState::Handshake;
    let mut session = PlaySession::new(0, modes.default_mode().id);
    let mut entity_counter = 0i32;
    let mut config_sent = false;
    let mut compression_enabled = 0u32;

    loop {
        let frame = match read_frame(&mut stream, compression_enabled).await {
            Some(f) => f,
            None => return,
        };
        let mut r = Reader::new(&frame);
        let id = match r.read_varint() {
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
                let resp = status_response(&motd, max_players, 1, 763);
                if write_frame(&mut stream, &resp, 0).await.is_err() {
                    return;
                }
                let _ = read_frame(&mut stream, 0).await;
                return;
            }
            ConnState::Login => {
                let username = r.read_string().unwrap_or_else(|| "player".into());
                let mut uuid = [0u8; 16];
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
                if compression > 0 {
                    let sc = crate::protocol::set_compression(compression);
                    if write_frame(&mut stream, &sc, 0).await.is_err() {
                        return;
                    }
                    compression_enabled = compression;
                }
                let ls = login_success(&uuid, &username);
                if write_frame(&mut stream, &ls, compression_enabled)
                    .await
                    .is_err()
                {
                    return;
                }
                entity_counter += 1;
                session = PlaySession::new(entity_counter, modes.default_mode().id);
                state = ConnState::Config;
            }
            ConnState::Config => {
                if id != 0x03 {
                    continue;
                }
                if !config_sent {
                    for p in config_packets() {
                        if write_frame(&mut stream, &p, compression_enabled)
                            .await
                            .is_err()
                        {
                            return;
                        }
                    }
                    config_sent = true;
                } else {
                    state = ConnState::Play;
                    for p in session.join_packets(&motd, max_players) {
                        if write_frame(&mut stream, &p, compression_enabled)
                            .await
                            .is_err()
                        {
                            return;
                        }
                    }
                    for cz in -1..=1 {
                        for cx in -1..=1 {
                            let blob = cache.get_or_build(cx, cz);
                            let cd = chunk_data(cx, cz, &blob);
                            if write_frame(&mut stream, &cd, compression_enabled)
                                .await
                                .is_err()
                            {
                                return;
                            }
                            session.chunks_sent += 1;
                        }
                    }
                }
            }
            ConnState::Play => {
                session.keep_alive_id = session.keep_alive_id.wrapping_add(1);
                let ka = keep_alive(session.keep_alive_id);
                let _ = write_frame(&mut stream, &ka, compression_enabled).await;
            }
        }
    }
}

/// Async accept loop; returns when `stop` is set.
pub async fn serve(
    listener: TcpListener,
    motd: String,
    max_players: u32,
    cache: Arc<ChunkCache>,
    compression: u32,
    modes: Arc<GamemodeManager>,
    stop: Arc<AtomicBool>,
) -> io::Result<()> {
    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_millis(50)) => {}
            res = listener.accept() => {
                match res {
                    Ok((stream, _)) => {
                        let motd = motd.clone();
                        let cache = Arc::clone(&cache);
                        let modes = Arc::clone(&modes);
                        tokio::spawn(async move {
                            handle_conn(stream, motd, max_players, cache, compression, modes).await;
                        });
                    }
                    Err(_) => break,
                }
            }
        }
    }
    Ok(())
}