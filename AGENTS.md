# AGENTS.md — Barracuda

Guidance for AI agents and automated bots working on this repository.

## Monorepo layout (`barracuda-main`)

- `crates/` — Rust Cargo workspace: `server` (lib `engine`), `protocol`,
  `nbt`, `world`, `ffi`.
- `native/` — C bare-metal core (allocator, fiber, SIMD, codec, io_uring, world,
  spatial, inventory, anticheat) + `CMakeLists.txt`.
- `launcher/` — Java launcher / JNA bridge (Gradle).
- `scripts/` — Python 3.12 developer helpers, codegen and automation (`bc-*`).
- `web/` — TypeScript admin/status dashboard (Biome).
- `plugins/` — Lua (`.luamc`) runtime lib + examples.
- `tests/` — protocol compliance, fuzz and integration tests.
- `docs/` — architecture, protocol matrix, FFI boundaries, i18n site.

## Build & test (mise + just — never Make)

- `just setup` — install toolchains, sync `uv` + `cargo` deps (locked).
- `just build` / `just build-release` — C + Rust + Java + web.
- `just run` — start the server locally.
- `just test` — cargo + ctest + pytest + protocol tests.
- `just bench` — tick-loop / chunk / packet benchmarks.
- `just lint` / `just format` — all linters & formatters.
- `just security` — audit, deny, gitleaks, zizmor, anti-tamper.
- `just check-all` — CI-parity gate; must be green before every PR.

## C ↔ Rust FFI contract

- C symbols are `extern "C"` with explicit `u32`/`ptr` + length pairs; every
  length is validated on both sides before a read/write.
- Rust `unsafe` is confined to `ffi`/`inventory`/`pool32`; each block carries a
  `// SAFETY:` invariant comment.
- The C core is built by `crates/server/build.rs` (via `cc`) and by
  CMake for standalone tests; both must stay in sync.

## Hard rules

- **Never use Perl or Make.** Python in `scripts/` is strictly for developer
  helpers/automation — never core server runtime.
- **Never `unwrap()`/`expect()`/`panic!`/slice-index** in packet parsing or the
  tick loop. A malformed client packet must never crash the server.
- **No stubs**: no `TODO`/`FIXME`/`unimplemented!()`/`todo!()`/empty functions.
- **Memory safety**: every network byte read/write is bounds-checked; C must be
  valgrind-clean. Do not weaken bounds checks, sandbox or instruction quotas.
- **Document every `unsafe` block** with a `// SAFETY:` invariant.
- **Always** use `uv`, `cargo`, `mise`, and `just`.
- **English** for all code, comments, docs and diagrams. Polish for chat.
- Do not commit build artifacts, secrets, or `.venv`/`node_modules`/`target`.

## Definition of done

`just check-all` = 0, no `TODO`/`unimplemented`, valgrind clean, `cargo fmt
--check` clean, and `cargo clippy` shows no NEW crash-prevention violations.
`unwrap_used`/`expect_used`/`panic`/`indexing_slicing` are `deny` in
`[workspace.lints]` and the whole workspace is currently deny-clean (the
`server` backlog has been burned down).