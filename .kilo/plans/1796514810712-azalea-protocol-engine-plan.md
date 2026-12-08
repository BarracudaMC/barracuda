# Plan: azalea-protocol pure-Rust engine (Minestom-like, 1500→4000 players)

## Goal
Replace the sync thread-per-connection server + hand-rolled `protocol.rs` with an
async **tokio + azalea-protocol** engine that is Minestom-like: the engine ships
blocks, physics, recipes, combat and optimizations; players only write gamemode
logic in `.luamc`. Copy proven segments from **PumpkinMC (AGPL-3.0)**, **Valence
(MIT)**, **Hyperion (Apache-2.0)** — all compatible with this repo's AGPL-3.0 —
and mark each copied segment's origin + license in a header comment.

Targets (acceptance):
- **1500 concurrent** players moving + chunks + pvp on **1.25 vCPU / 2 GB**.
- **4000 concurrent** alive on **3 vCPU / 8 GB**.
- Low network (compression + view-distance streaming) and low RAM (SoA hot + LRU).
- No unexpected disconnects under load (the reported `ECONNRESET -104` is a
  stability symptom to eliminate, not a feature).

## Locked decisions
1. **Architecture**: tokio multi-thread runtime; azalea-protocol for packet
   encode/decode, varint, NBT, connection framing. Async tasks per connection
   (not OS threads).
2. **Pure Rust**: drop the C core from the server path. `AGENTS.md`, `README.md`,
   `docs/architecture.md` must be updated to reflect this (implementation phase).
3. **Scope**: Minestom-like full engine (blocks, physics, recipes, combat,
   inventory, mobs-lite) + optimizations. Gamemode logic is scripted in `.luamc`.
4. **Chunks**: pure-Rust SoA hot store + palette/bit-pack wire format + LRU
   eviction + region-file cold spill (Valence-style); view-distance streaming,
   dirty-batched.

## Architecture (target)

### Component view
```mermaid
flowchart TB
  C[Client 1.21.x] -->|TCP| L[tokio listener\nSO_REUSEPORT]
  L --> CN[Connection task\nazalea-protocol codec + compression]
  CN -->|bounded mpsc| WQ[World/Entity command queue]
  CN <-->|delta packets| NQ[Per-conn outbound]
  WQ --> TS[Tick scheduler 20 TPS\ntokio interval]
  TS --> W[World: SoA hot + LRU + region cold]
  TS --> E[Entity registry + tracking/culling]
  TS --> P[Physics + collision]
  TS --> CB[Combat / pvp]
  TS --> B[Block registry + recipes]
  TS --> G[Gamemode scripts .luamc / mlua]
  W --> NQ
  E --> NQ
  CB --> NQ
  G --> WQ
```

### Concurrency model
- **One tokio task per connection** (not OS thread). Shared state via
  `Arc<...>` + sharded `dashmap`/`papaya` (lock-free reads) + `arc-swap` for
  hot config/registry snapshots.
- **Tick loop** = single `tokio::time::interval` at 20 TPS driving systems in a
  fixed order; each system has a dev-only time budget (warn if over).
- **Connection I/O** decoupled from tick: per-conn bounded outbound channel
  (backpressure); tick pushes delta packets, a writer task drains + compresses.
- **No blocking calls in async tasks**; all timers via tokio.

### Module map (`crates/server/src/`)
| Module | Responsibility |
|--------|----------------|
| `net/` | listener, connection task, codec (azalea), compression, batching, backpressure |
| `tick/` | scheduler, system order, timing budgets |
| `world/` | chunk SoA, palette/bit-pack, LRU, region cold store, streaming |
| `entity/` | registry, movement, tracking, culling, delta packets |
| `block/` | block registry, place/break, block-entities-lite |
| `physics/` | gravity, AABB vs block grid, step order |
| `recipe/` | shaped/shapeless/smelting, inventory, items |
| `combat/` | ray-AABB hit, damage, health, death/respawn, knockback |
| `script/` | mlua host, `.luamc` loading, thread-safe handles, gamemode registry |
| `config/` | `EngineConfig` wiring to tokio workers + budgets |

### Data flow (join → play)
```mermaid
sequenceDiagram
  participant C as Client
  participant N as Net task
  participant T as Tick
  participant W as World
  C->>N: handshake(login)
  N->>C: login success + set compression
  C->>N: login ack
  N->>C: registry data + finish config
  C->>N: ack finish
  N->>T: register player
  T->>W: load spawn chunks
  W-->>N: chunk blobs
  N->>C: join game + chunks (compressed)
  loop 20 TPS
    C->>N: position/look
    N->>T: movement
    T->>W: physics/stream
    T-->>N: delta packets
    N->>C: keep-alive + deltas
  end
```

### Tick system order (per tick)
1. timers/script callbacks → 2. player input drain → 3. physics/collision →
4. entity move/track → 5. combat resolution → 6. block updates →
7. chunk stream (dirty-batched) → 8. keep-alive/flush → 9. timing report (dev).
- One tokio task per connection; shared state behind `Arc`/dashmap/mpsc.
- Tick loop = tokio interval (20 TPS) driving physics, entity move, chunk
  streaming, keep-alive; per-system time budget (dev only).

## Phases (ordered)

### Phase 0 — Scaffolding & deps
- Add `tokio` (rt-multi-thread, net, sync, time), `azalea-protocol`,
  `azalea-auth` (offline), `dashmap`, `bytes`, `flate2` (already), `fastnbt`
  (or azalea nbt), `ahash`, `papaya`/`arc-swap` as needed. Update `Cargo.lock`.
- New module layout under `crates/server/src/`: `net/`, `world/`, `entity/`,
  `block/`, `physics/`, `recipe/`, `combat/`, `tick/`, `script/`.
- Keep `protocol.rs` only as a thin re-export/shim until Phase 2 deletes it.
- Update `AGENTS.md`/`README`/`docs/architecture.md` (pure Rust, no C core).
- Validate: `cargo build --workspace`, `cargo test`.

### Phase 1 — Async connection + login/config/play (azalea)
- Replace `server.rs`/`network.rs` with tokio listener + per-conn task using
  azalea-protocol `Connection`/packet codecs; keep handshake→status→login→config
  →play sequence (registries, dimension codec, finish) already implemented.
- Compression (Set Compression + zlib) and batching on the async write path.
- Backpressure: bounded per-conn outbound channel; drop/close on overflow.
- Remove `thread::spawn` per conn and the blocking `read_frame`/`write_frame`.
- Validate: real 1.21 client joins; `loadtest` harness connects N async clients.

### Phase 2 — World: SoA hot + region cold + streaming
- Port `worldgen` + chunk SoA into `world/` (pure Rust); palette + bit-pack
  serialize (reuse `nbt` crate); LRU eviction; region-file cold store.
- View-distance streaming: send only chunks in radius, dirty-batched, coalesced.
- Integrate with tick loop; cap hot set to fit RAM budget (config).
- Copy chunk-streaming segment from **Valence (MIT)** / **Pumpkin (AGPL)**,
  mark origin.
- Validate: 1500/4000 synthetic players get chunks; RAM stays under budget.

### Phase 3 — Entities, movement, physics, collision
- Entity registry + per-player movement (serverbound position/look), delta
  position packets, entity tracking/culling.
- Physics: gravity, AABB collision vs block grid; step order in tick.
- Copy entity-tracking segment from **Pumpkin (AGPL)**, mark origin.
- Validate: players move/jump/collide; no tunneling at 20 TPS.

### Phase 4 — Blocks, recipes, inventory, combat (Minestom-like)
- Block registry (id→props), place/break, block entities-lite.
- Recipe system (shaped/shapeless/smelting) + inventory + items.
- Combat: hit detection (ray-AABB), damage, health, death/respawn, knockback.
- Copy combat segment from **Hyperion (Apache-2.0)**, mark origin.
- Validate: pvp damage/kill/respawn; crafting works.

### Phase 5 — Gamemode scripting + optimizations
- Wire `.luamc` (mlua) to the async world (thread-safe handles); built-in
  survival/creative/adventure/spectator + `register_gamemode` (have it).
- Apply the full optimization set (see **Optimizations** below).
- Validate: scripted bedwars/guilds run; perf targets met.

### Phase 6 — Load test & acceptance
- Extend `loadtest` to 1500 (1.25 vCPU/2GB) and 4000 (3 vCPU/8GB): all moving,
  streaming chunks, pvp. Measure tick time, RSS, net bytes.
- Soak test for disconnects (ECONNRESET) — must be zero unexpected.
- Gate: `just check-all` green; targets met within budget.

## Copy sources & license marking
- PumpkinMC → AGPL-3.0 (compatible). Valence → MIT. Hyperion → Apache-2.0.
- Each copied file/segment gets a header: `// Adapted from <Project> (<License>) <path>`.
- Do not copy GPL-only code; keep provenance list in `docs/THIRD_PARTY.md`.

## Performance budget (config-driven)
- `view_distance`, `chunk_cache`, `entity_budget`, `compression_threshold`,
  `tick_rate`, `worker_threads` (tokio) — already in `EngineConfig`; wire to tokio.
- Hot chunk cap sized so 1500@2GB and 4000@8GB stay under ~70% RSS.

## Optimizations (full set)

### CPU / tick
- **SoA entities** (id-indexed arrays) — cache-friendly, vectorizable movement.
- **Fixed 20 TPS tick** with per-system time budgets; skip non-dirty systems.
- **Dirty flags / change lists** — only touched chunks/entities broadcast.
- **View-distance + entity culling** — per-player visible set, not global.
- **Spatial hash / grid** for collision + radius queries (O(1) cell lookup).
- **Ray-AABB** with early-out for pvp hit; batch damage per tick.
- **Lock sharding** (dashmap/papaya) + `arc-swap` snapshots → lock-free reads.
- **`parking_lot`** mutexes (no poisoning), `ahash` for maps.
- **SIMD** (std::simd / wide) for movement + AABB batches.
- **Arena/object pools** per tick for transient packets (no per-packet malloc).

### Memory / RAM
- **Chunk SoA** columnar blocks (u16 palette) — 1–4 KB/section vs 32 KB naive.
- **Palette + bit-pack** compression in memory and on wire.
- **LRU hot set** capped to budget; **region-file cold** spill (Valence-style).
- **Chunk cache** shared across players (one encode per chunk, `Arc<Vec<u8>>`).
- **Streaming**: only view-distance chunks, dirty-batched, coalesced per flush.
- **`Box<[T]>`/thin vecs**, `smallvec` for small packets, `bytes::Bytes` for blobs.
- **Arena reset per tick** for per-tick allocations.

### Network
- **zlib compression** above threshold (Set Compression) — big win for chunks.
- **Packet batching / coalescing** per flush (fewer syscalls).
- **Delta position** (bit-packed) instead of full doubles.
- **TCP_NODELAY**, `SO_REUSEPORT` listener, io_uring (tokio-uring) optional.
- **Backpressure** bounded channels; drop low-priority deltas before chunks.
- **Keep-alive** adaptive (only when idle), not per-packet.

### Data structures / algorithms
- **Zero-copy** reads where possible (`Bytes`), `from_raw_parts` avoided.
- **Precomputed** block flags (solid/liquid/transparent) lookup table.
- **Recipe index** by grid pattern hash → O(1) match.
- **Incremental** world edits (only changed sections re-serialized).

### Config knobs (targets)
| Knob | 1500 @1.25vCPU/2GB | 4000 @3vCPU/8GB |
|------|--------------------|-----------------|
| view_distance | 4–6 | 6–8 |
| chunk_cache | 1024 | 4096 |
| entity_budget | 4000 | 12000 |
| compression_threshold | 256 | 256 |
| worker_threads | 1–2 | 3 |
| tick_rate | 20 | 20 |

## Risks
- azalea-protocol version churn / API drift → pin exact version.
- Pvp/physics correctness at scale → phase-gated tests.
- Dropping C core contradicts repo mandate → update docs in Phase 0.
- Copy licensing → mark + THIRD_PARTY.

## Validation
- `cargo build --workspace`, `cargo test`, `just check-all` green each phase.
- Real 1.21 client join/move/pvp; `loadtest` at both targets; soak for disconnects.

## Out of scope
- Redstone, full mob AI, world edit, plugins marketplace, cross-version proxy.

## Open questions
- None blocking. (Implementation agent: switch from plan to an implementation-capable agent.)