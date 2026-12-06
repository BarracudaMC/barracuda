#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

/*
 * Barracuda Engine - standalone binary (for testing / direct run).
 * Binds the live server and runs until Ctrl-C.
 */

use engine::server::Server;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    let bind = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:25565".to_string());
    let stop = Arc::new(AtomicBool::new(false));
    let server = Server::new(&bind, "Barracuda", 5000, 4096, stop)
        .with_compression(256)
        .with_gamemodes("survival");
    if let Err(e) = server.run() {
        eprintln!("server error: {e}");
        std::process::exit(1);
    }
    let _ = Ordering::SeqCst;
}
