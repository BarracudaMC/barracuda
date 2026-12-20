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

use engine::BarracudaEngine;
use engine::EngineConfig;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    let bind = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:25565".to_string());
    let stop = Arc::new(AtomicBool::new(false));

    let config = EngineConfig {
        bind,
        ..EngineConfig::default()
    };
    let mut engine = match BarracudaEngine::new(config) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("engine error: {e}");
            std::process::exit(1);
        }
    };

    if let Err(e) = engine.start() {
        eprintln!("engine start error: {e}");
        std::process::exit(1);
    }

    let stop2 = stop.clone();
    std::thread::spawn(move || {
        while !stop2.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    });

    while !stop.load(Ordering::SeqCst) {
        engine.tick(50);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    let _ = engine.stop();
    let _ = Ordering::SeqCst;
}
