# Architecture

## Layers

| Layer | Language | Responsibility |
|-------|----------|----------------|
| Core | C (bare metal) | allocator, fiber scheduler, SIMD, codec, io_uring, physics, vanilla registry |
| Engine | Rust | network, tiered world, entity SoA, LuaJIT runtime, event bus, plugins |
| Launcher | Java | hosting watchdog, loads native libs, pipes stdin/stdout |
| Scripts | LuaJIT | `.luamc` actors, hot reload, sandbox, Plug&Play |
| LSP | TypeScript | `.luamc` completion/hover/diagnostics |

## Data flow

```mermaid
flowchart LR
    C[Client] -->|TCP| N[io_uring zero-copy C]
    N --> CD[SIMD VarInt codec C]
    CD --> Q[Lock-free MPSC ring]
    Q --> R[Rust engine dispatch]
    R --> EB[EventBus]
    EB --> L[LuaJIT actor .luamc]
    R --> E[Entity SoA tick C]
    E --> DS[Delta snapshot]
    DS --> CD
    CD --> N
    R --> W[World tiered: hot RAM / LMDB]
    W --> SP[Spatial grid C]
    R --> AC[AntiCheat dumb-AI]
```

See `diagrams/dataflow.mmd`, `diagrams/layers.mmd`, `diagrams/sequence.mmd`.

## Tick loop (20 TPS)

1. `bc_frame_reset` — O(1) reclaim of tick temporaries.
2. Network: drain io_uring rings, decode packets (SIMD VarInt, bounds-checked).
3. EventBus dispatch → Lua actors (opt-in, no FFI if no subscriber).
4. Entity SoA tick (SIMD gravity/velocity + AABB collision via registry).
5. World tick (flush dirty chunks to cold tier).
6. Delta snapshot → encode → zero-copy send.
7. AntiCheat eval (O(1) checks) + dumb-AI learner (off-tick).

## Memory model

- **Frame arena**: one allocation at startup, `offset=0` reset each tick.
- **Size-class allocator**: power-of-two classes, thread-local free lists.
- **Compressed 32-bit refs**: handles into 64-bit heap (<4 GB).
- **SoA**: cache-line aligned (64 B) arrays, quantized rotation/velocity.
- **MAP_32BIT pool**: low-2 GB region for LuaJIT states.

## Threading

- **1 core**: no queues, direct execution.
- **N cores**: work-stealing fiber scheduler, core pinning, priorities.
- **1 dedicated net thread**: io_uring, isolated from workers.

## World storage

- **Hot tier**: RAM chunks (columnar SoA, CoW shared).
- **Cold tier**: LMDB (embedded), LRU eviction, async flush.
- **Palette compression**: 1–8 bits per block per 16³ section.

## Anti-cheat

```mermaid
flowchart LR
    A[bc_ac_feed] --> B[rolling stats ring]
    B --> C[check stack O(1)]
    C --> D{score > threshold?}
    D -->|yes| E[emit ac.violation]
    D -->|no| F[decay]
    E --> G[Rust dumb-AI: known/novel]
    G -->|known| H[penalty]
    G -->|novel| I[learn + DB]
    I --> H
```

See `diagrams/anticheat.mmd`.