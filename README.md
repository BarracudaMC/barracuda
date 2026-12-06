<div align="center">

<img src="docs/site/assets/banner-hero.svg" alt="Barracuda" width="100%" />

# Barracuda

**A high-performance Minecraft server engine — scripted in Lua, built in Rust and C.**

[![CI](https://github.com/barracuda/barracuda/actions/workflows/ci.yml/badge.svg)](https://github.com/barracuda/barracuda/actions/workflows/ci.yml)
[![Security](https://github.com/barracuda/barracuda/actions/workflows/security.yml/badge.svg)](https://github.com/barracuda/barracuda/actions/workflows/security.yml)
[![Release](https://img.shields.io/github/v/release/barracuda/barracuda?sort=semver)](https://github.com/barracuda/barracuda/releases)
[![License: AGPL v3](https://img.shields.io/badge/License-AGPL_v3-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange?logo=rust)](https://www.rust-lang.org)
[![Python](https://img.shields.io/badge/python-3.12%2B-blue?logo=python)](https://www.python.org)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)

[Quick start](#quick-start) · [Features](#features) · [Architecture](#architecture) · [Benchmarks](#benchmarks) · [Layout](#repository-layout) · [Docs](#documentation)

</div>

---

Barracuda is a modular Minecraft 1.21 server engine. You write gameplay in
plain Lua (`.luamc`) with hot reload; the engine handles networking, the world
and a fixed 20 TPS tick loop on a bare-metal C core. A small Java launcher
starts and supervises the process.

## Quick start

```sh
mise install && just setup && just run
```

The server listens on `0.0.0.0:25565`. Connect any Minecraft 1.21 client, or
launch the Java wrapper with `just launcher`.

A complete server is one file:

```lua
-- plugins/hello.luamc
Server.on("join", function(p)
    p:say("Welcome!")
end)
```

## Features

- **Lua scripting** — `Server`, `Player`, `Util`, `UI` globals, no `require`, hot reload.
- **Custom allocator, fibers, SIMD, io_uring** — zero-copy networking and SoA entities.
- **Light** — 16 MB Java watchdog; targets 1500–5000 players on 2–8 GB.
- **Safe by construction** — bounds-checked bytes; no `unwrap`/`panic` on packet input; Lua sandbox + instruction quota.
- **Polyglot** — Rust engine, C core, Java launcher, TypeScript dashboard, Python tooling.
- **Intelligent auto-moderator** — fuses rules, statistics and learned signatures into explainable tiered actions (see `crates/server/src/auto_moderator.rs`).
- **Multi-gamemode network** — one instance, many modes; ships survival/creative/adventure/spectator, players script bedwars/guilds in `.luamc` via `barracuda.register_gamemode`.
- **Low-bandwidth network** — optional zlib packet compression (`network.compression_threshold`) and packet batching.

## Architecture

```mermaid
flowchart TD
    MC[Minecraft 1.21 client] -->|packets| SRV[server engine]
    SRV -->|FFI| CORE[native C core]
    SRV --- PROTO[protocol]
    SRV --- NBT[nbt]
    SRV --- WORLD[world]
    LUA[.luamc plugins] -->|LuaJIT| SRV
    UI[web dashboard] -->|/status| SRV
    JAVA[Java launcher] -->|spawns| SRV
```

## Benchmarks

Measured with `BC_PLAYERS=… just bench` (chunk wave = 9 chunks built + cached
gets for every player; lower is better):

| Tier | Players | Chunk wave (cached) | Chunk wave (uncached) | Entity tick | Broadcast |
|------|--------:|--------------------:|----------------------:|------------:|----------:|
| 1.25 vCPU / 2 GB | 1500 | **72 µs** | 216 ms | 6.6 µs | 109 µs |
| 3 vCPU / 8 GB | 3000 | **143 µs** | 449 ms | 13.7 µs | 182 µs |
| 16 vCPU / 64 GB | 8000 | **411 µs** | 1.19 s | 41 µs | 759 µs |

Chunk streaming is O(chunks) per join wave, not O(chunks × players). See
[`docs/perf-1500.md`](docs/perf-1500.md).

## Repository layout

| Path | Language | Purpose |
|------|----------|---------|
| `crates/` | Rust | Workspace: `server` (lib `engine`), `protocol`, `nbt`, `world`, `ffi` |
| `native/` | C | Allocator, fibers, SIMD, codec, io_uring, world, spatial, inventory, anti-cheat |
| `launcher/` | Java | Launcher + JNA bridge |
| `scripts/` | Python 3.12 | Developer helpers, codegen, automation (`bc-*`) |
| `web/` | TypeScript | Admin / status dashboard |
| `plugins/` | Lua | Runtime library + example scripts |
| `tests/` | — | Protocol, fuzz, integration tests |
| `docs/` | — | Architecture, protocol matrix, FFI boundaries, perf |

## Documentation

- Website: [`docs/site/index.html`](docs/site/index.html)
- [How it works](docs/site/how.html) · [API](docs/site/api.html) · [Events](docs/site/events.html) · [Examples](docs/site/examples.html)
- Architecture & FFI: [`docs/`](docs/)
- Performance: [`docs/perf-1500.md`](docs/perf-1500.md)

## Development

```sh
just setup      # toolchains + locked deps
just build      # C + Rust + Java + web
just test       # cargo + ctest + pytest + protocol
just lint       # fmt, clippy, ruff, basedpyright, biome
just security   # audit, deny, gitleaks, zizmor, anti-tamper
just check-all  # CI parity
```

## Contributing

Contributions are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md). Please run
`just check-all` before opening a PR.

## License

[AGPL-3.0](LICENSE). Security policy: [SECURITY.md](SECURITY.md).

## Contributors

Thanks to everyone who makes Barracuda better. Add yourself with
`@all-contributors add @yourname for code,doc` on any PR.

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- ALL-CONTRIBUTORS-LIST:END -->