#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

//! Barracuda C ABI contracts shared with the Java launcher (via JNA).
//!
//! These `#[repr(C)]` types mirror the C structs in
//! `native/core/include/barracuda/core.h`. They are the single source of truth
//! for the FFI boundary: the Rust engine, the native core and the JVM launcher
//! must all agree on this layout. Do not change a field without bumping the
//! ABI version and updating every side.

/// ABI version. Increment on any breaking layout change.
pub const BC_ABI_VERSION: u32 = 1;

/// Minecraft listen port used by the launcher and container.
pub const BC_DEFAULT_PORT: u16 = 25565;

/// Status codes returned across the FFI boundary (0 == success).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum BcStatus {
    /// Success.
    Ok = 0,
    /// Invalid argument (e.g. null pointer where one was required).
    InvalidArgument = 1,
    /// Engine failed to start.
    StartFailed = 2,
    /// Engine already running.
    AlreadyRunning = 3,
}

/// A borrowed UTF-8 string view (pointer + length). Not owned by Rust.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BcStr {
    /// Pointer to UTF-8 bytes (may be null when `len == 0`).
    pub ptr: *const u8,
    /// Number of bytes.
    pub len: usize,
}

/// A 128-bit UUID as two little-endian halves (matches `bc_uuid_t`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BcUuid {
    /// Most-significant bits.
    pub hi: u64,
    /// Least-significant bits.
    pub lo: u64,
}

/// A block position (matches `bc_pos_t`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BcPos {
    /// X coordinate.
    pub x: i32,
    /// Y coordinate.
    pub y: i32,
    /// Z coordinate.
    pub z: i32,
}

/// The C entry points the launcher resolves through JNA.
///
/// ```text
/// int  bc_engine_start(const char *config_path); // blocking
/// void bc_engine_stop(void);
/// void bc_engine_dispatch_command(const char *cmd);
/// ```
pub mod symbols {
    /// Start the engine (blocking). Returns a [`super::BcStatus`] as `i32`.
    pub const BC_ENGINE_START: &str = "bc_engine_start";
    /// Signal the engine to stop.
    pub const BC_ENGINE_STOP: &str = "bc_engine_stop";
    /// Dispatch a console command line.
    pub const BC_ENGINE_DISPATCH_COMMAND: &str = "bc_engine_dispatch_command";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_ok_is_zero() {
        assert_eq!(BcStatus::Ok as i32, 0);
    }

    #[test]
    fn default_port_is_minecraft() {
        assert_eq!(BC_DEFAULT_PORT, 25565);
    }
}
