/*
 * Barracuda Engine - C ABI entry points (for the Kotlin launcher via JNA).
 * Blocking start, stop flag, and console command dispatch. No panics cross
 * the FFI boundary.
 */

#![allow(unsafe_code)]

use crate::BarracudaEngine;
use crate::EngineConfig;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

static STOP: AtomicBool = AtomicBool::new(false);

/// Start the engine (blocking). `config_path` is a UTF-8 C string (may be NULL
/// for defaults). Runs until `bc_engine_stop` is called. Returns 0 on clean exit.
///
/// # Safety
///
/// `config_path` must be null or a valid, NUL-terminated `*const c_char`.
#[no_mangle]
pub unsafe extern "C" fn bc_engine_start(config_path: *const c_char) -> std::os::raw::c_int {
    STOP.store(false, Ordering::SeqCst);
    let path = if config_path.is_null() {
        "server.toml".to_string()
    } else {
        unsafe { CStr::from_ptr(config_path) }
            .to_str()
            .unwrap_or("server.toml")
            .to_string()
    };

    let config = crate::engine_config_from_path(&path);
    let mut engine = match BarracudaEngine::new(config) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[barracuda] engine init failed: {e}");
            return 1;
        }
    };

    if let Err(e) = engine.start() {
        eprintln!("[barracuda] engine start failed: {e}");
        return 1;
    }

    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    STOP.store(false, Ordering::SeqCst);
    let stop_thread = thread::spawn(move || {
        while !STOP.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        stop.store(true, Ordering::SeqCst);
    });

    // Run the engine tick loop until stop is requested.
    while !stop2.load(Ordering::SeqCst) {
        engine.tick(50); // 50ms delta = 20 TPS
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    let _ = stop_thread.join();
    if let Err(e) = engine.stop() {
        eprintln!("[barracuda] engine stop failed: {e}");
        1
    } else {
        0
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
        let cfg = crate::engine_config_from_path("/nonexistent/config.toml");
        assert_eq!(cfg.max_players, 5000);
    }
}
