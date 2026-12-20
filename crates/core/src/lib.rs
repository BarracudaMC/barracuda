//! Barracuda Core — pure Rust bare-metal engine infrastructure.
//!
//! All Linux syscalls go through the `nix` crate (no raw `unsafe` syscall wrappers).
//! io_uring is used for zero-copy networking with `nix` epoll/blocking fallback.
//! No `unsafe` unless absolutely unavoidable; every `unsafe` block carries a
//! `// SAFETY:` invariant comment.

#![warn(unsafe_code)]
#![warn(missing_docs)]

pub mod allocator;
pub mod anti_ddos;
pub mod anti_proxy;
pub mod anti_vpn;
pub mod block_physics;
pub mod cidr;
pub mod codec;
pub mod io_uring;
pub mod lighting;
pub mod math;
pub mod net;
pub mod noise;
pub mod pathfind;
pub mod simd;
pub mod spatial;
pub mod inventory;

/// Re-export commonly used types for downstream crates.
pub use math::{AABB, BlockPos, ChunkSection, Vec3};
