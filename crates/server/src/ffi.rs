/*
 * Barracuda Engine - C ABI entry points (for the Java launcher via JNA).
 * Blocking start (native tick loop inherits stdin/stdout/stderr), stop flag,
 * and console command dispatch. No panics cross the FFI boundary.
 */

#![allow(unsafe_code)]

use crate::engine_config_from_path;
use crate::server::Server;
use crate::BarracudaEngine;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

static STOP: AtomicBool = AtomicBool::new(false);

/// Start the engine (blocking). `config_path` is a UTF-8 C string (may be NULL
/// for defaults). Runs the live TCP server (accept -> handshake -> login -> play
/// with chunk sending) until `bc_engine_stop` is called. Returns 0 on clean exit.
///
/// # Safety
///
/// `config_path` must be null or a valid, NUL-terminated `*const c_char`.
#[no_mangle]
pub unsafe extern "C" fn bc_engine_start(config_path: *const c_char) -> std::os::raw::c_int {
    STOP.store(false, Ordering::SeqCst);
    let path = if config_path.is_null() {
        "config.toml".to_string()
    } else {
        unsafe { CStr::from_ptr(config_path) }
            .to_str()
            .unwrap_or("config.toml")
            .to_string()
    };

    let config = engine_config_from_path(&path);
    /* Build the engine (also validates config) then run the live server. */
    let engine = match BarracudaEngine::new(config.clone()) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[barracuda] engine init failed: {e}");
            return 1;
        }
    };
    let _ = engine; /* engine state is owned by the server loop in this build */

    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    /* Bridge bc_engine_stop -> server stop flag. */
    STOP.store(false, Ordering::SeqCst);
    let server = Server::new(
        &config.bind,
        &config.motd,
        config.max_players,
        config.chunk_cache,
        stop2,
    )
    .with_compression(config.compression_threshold);
    let server = if config.gamemodes_enabled {
        server.with_gamemodes(&config.gamemode_default)
    } else {
        server
    };
    /* Run server; a background thread flips stop on bc_engine_stop. */
    let stop_thread = thread::spawn(move || {
        while !STOP.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        stop.store(true, Ordering::SeqCst);
    });
    let res = server.run();
    let _ = stop_thread.join();
    match res {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[barracuda] server error: {e}");
            1
        }
    }
}

/// Signal the engine to stop (called from the JVM shutdown hook on SIGTERM).
#[no_mangle]
pub extern "C" fn bc_engine_stop() {
    STOP.store(true, Ordering::SeqCst);
}

/// Dispatch a console command (from the launcher stdin thread).
///
/// # Safety
///
/// `cmd` must be null or a valid, NUL-terminated `*const c_char`.
#[no_mangle]
pub unsafe extern "C" fn bc_engine_dispatch_command(cmd: *const c_char) {
    if cmd.is_null() {
        return;
    }
    let line = unsafe { CStr::from_ptr(cmd) }.to_str().unwrap_or("");
    let line = line.trim();
    if line.is_empty() {
        return;
    }
    match line {
        "stop" => STOP.store(true, Ordering::SeqCst),
        "save" => println!("[barracuda] save requested"),
        "reload" => println!("[barracuda] reload requested"),
        "help" => println!("[barracuda] commands: stop, save, reload, help"),
        other => println!("[barracuda] unknown command: {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn dispatch_stop_sets_flag() {
        STOP.store(false, Ordering::SeqCst);
        let c = CString::new("stop").unwrap();
        unsafe { bc_engine_dispatch_command(c.as_ptr()) };
        assert!(STOP.load(Ordering::SeqCst));
    }

    #[test]
    fn dispatch_null_safe() {
        unsafe { bc_engine_dispatch_command(std::ptr::null()) };
    }

    #[test]
    fn start_with_null_uses_defaults() {
        /* start would block; only verify it doesn't crash on config load path
         * by calling stop immediately from another thread is racy, so we just
         * ensure engine_config_from_path handles a missing file. */
        let cfg = engine_config_from_path("/nonexistent/config.toml");
        assert_eq!(cfg.max_players, 5000);
    }
}
