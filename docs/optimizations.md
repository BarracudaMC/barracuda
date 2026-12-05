# Optimizations (49)

## I. Memory & CPU (core-c)

1. **Frame Arena** — single allocation; tick temporaries cleared by `offset=0`.
2. **Cache-line align (64 B)** — SoA arrays `aligned(64)`, no false sharing.
3. **MAP_32BIT LuaJIT pool** — low-2 GB region for `.luamc` states.
4. **Pure SoA player** — `pos_x/y/z`, `yaw`, `pitch`, `hp`, `flags` arrays.
5. **SIMD AVX2/NEON distance** — 8 players per cycle for PvP/tracker.
6. **SIMD VarInt codec** — branchless `tzcnt`/`pext`.
7. **Zero-copy SPSC/MPSC rings** — no mutexes, no syscall waits.
8. **Prefetching** — `__builtin_prefetch` next player in physics loop.
9. **Quantization** — yaw/pitch `uint8`, velocity `int16` fixed-point.
10. **Bit-packed flags** — 16 states in one `uint16`.

## II. Network & Protocol (io_uring + Zstd)

11. **IORING_OP_SEND_ZC** — zero-copy send to NIC.
12. **Registered buffers** — `io_uring_register_buffers` at startup.
13. **Broadcast cache per version** — serialize+compress once per group.
14. **TCP_CORK / MSG_MORE** — coalesce per-player tick sends.
15. **Adaptive tickrate** — 8 / 16–32 / >32 blocks → 1 / 3–4 / 20 ticks.
16. **Drop far head rotation** — skip MoveEntityRot >16 blocks.
17. **Per-thread Zstd ctx** — reused compressor (level 1–3).
18. **Dynamic threshold 512** — skip small packets.
19. **proto_lut.h O(1)** — 1.21–26.3 → canonical id translation.
20. **Socket rate-limit** — drop spam in C before Rust.

## III. World, Chunks, Physics

21. **CoW shared chunks** — copy 16³ section on first write.
22. **Pre-meshed cache** — pre-serialized LevelChunkWithLight in RAM.
23. **Palette compression** — 1–8 bits per block.
24. **Zero random ticks** — off by default; enable per `.luamc`.
25. **No light sim (fullbright)** — static light in section header.
26. **Uniform spatial grid** — O(N) insert, O(k) query.
27. **Fast AABB** — 4–6 blocks under feet/torso only.
28. **Sleep state AFK** — skip physics after 20 idle ticks.
29. **Ephemeral arenas** — RAM-only, no disk I/O.
30. **View-distance 3–4** — smaller chunk packets.

## IV. Threading, PvP, AntiCheat

31. **Adaptive scheduler** — 1 core no queues; N work-stealing.
32. **1 dedicated net thread** — isolated io_uring.
33. **Lag-comp ring (20 ticks)** — player position history.
34. **SIMD ray-AABB (slab)** — reach/hitbox.
35. **Event-driven AC prediction** — simulate only over threshold.
36. **Combine dmg/knockback** — one tick buffer.
37. **FSM mob AI** — no A*/Brain, straight-line to nearest.
38. **AI time budget (1.5 ms/tick)** — cap, defer rest.
39. **No String allocs** — FNV-1a/xxHash u64 + u32 indices.
40. **LTO + panic=abort** — `lto="fat"`, `codegen-units=1`.

## V. Scripting & Launcher

41. **Actor isolation** — 1 LuaJIT VM per arena.
42. **Bytecode cache (.luac)** — compile once.
43. **Opt-in dispatch** — skip FFI if no subscriber.
44. **Event batching** — one loop, not N FFI calls.
45. **No table allocs in hot paths** — primitives + ffi pointers.
46. **Instruction quota hook** — suspend runaway scripts.
47. **Brigadier pre-registration** — compile command tree once.
48. **String interning** — block/item/sound → int32.
49. **Java launcher `-Xmx16M -XX:+UseSerialGC`** — 99.8% RAM to native.

## Validation

- `make all` / `make test` green; valgrind 0 errors/0 leaks.
- `grep TODO/unimplemented = 0`.
- Perf smoke: `bc_ac_eval` < 100 ns/player; spatial insert O(N).