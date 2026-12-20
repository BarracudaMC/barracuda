# AGENTS.md — Barracuda

Guidance for AI agents and automated bots working on this repository.

## Monorepo layout (`barracuda-main`)

- `crates/` — Rust Cargo workspace: `server` (lib `engine`), `protocol`,
  `nbt`, `world`, `core` (allocator, SIMD, codec, io_uring, spatial, inventory,
  anticheat).
- `launcher/` — Kotlin launcher / native bridge (Gradle Kotlin DSL).
- `scripts/` — Python 3.12 developer helpers, codegen and automation (`bc-*`).
- `web/` — TypeScript admin/status dashboard (Biome).
- `plugins/` — Lua (`.luamc`) runtime lib + examples.
- `tests/` — protocol compliance, fuzz and integration tests.
- `docs/` — architecture, protocol matrix, i18n site.

## Build & test (mise + just — never Make)

- `just setup` — install toolchains, sync `uv` + `cargo` deps (locked).
- `just build` / `just build-release` — Rust + Kotlin + web.
- `just run` — start the server locally.
- `just test` — cargo + gradle + pytest + protocol tests.
- `just bench` — tick-loop / chunk / packet benchmarks.
- `just lint` / `just format` — all linters & formatters.
- `just security` — audit, deny, gitleaks, zizmor, anti-tamper.
- `just check-all` — CI-parity gate; must be green before every PR.

## Hard rules

- **Never use C, CMake, Perl, or Make.** All core engine functionality lives in
  pure Rust (`crates/`).
- **Never use Java for new launcher code** — use Kotlin (`.kt` / `build.gradle.kts`).
- Python in `scripts/` is strictly for developer helpers/automation — never core
  server runtime.
- **Never `unwrap()`/`expect()`/`panic!`/slice-index** in packet parsing or the
  tick loop. A malformed client packet must never crash the server.
- **No stubs**: no `TODO`/`FIXME`/`unimplemented!()`/`todo!()`/empty functions.
- **Memory safety**: every network byte read/write is bounds-checked. Avoid
  `unsafe` wherever possible; any strictly required `unsafe` block must carry
  a `// SAFETY:` invariant comment. Do not weaken bounds checks, sandbox, or
  instruction quotas.
- **Always** use `uv`, `cargo`, `mise`, and `just`.
- **English** for all code, comments, docs and diagrams. Polish for chat.
- Do not commit build artifacts, secrets, or `.venv`/`node_modules`/`target`.

## Definition of done

`just check-all` = 0, no `TODO`/`unimplemented`, `cargo fmt --check` clean, and
`cargo clippy` shows no NEW crash-prevention violations.
`unwrap_used`/`expect_used`/`panic`/`indexing_slicing` are `deny` in
`[workspace.lints]` and the whole workspace is currently deny-clean (the
`server` backlog has been burned down).
