# CLAUDE.md — Barracuda

This file mirrors `AGENTS.md` for Claude-based tools. Read `AGENTS.md` for the
full contract; the essentials:

- Monorepo `barracuda-main`: `crates/` (Rust), `native/` (C), `launcher/`
  (Java), `scripts/` (Python 3.12), `web/` (TypeScript), `plugins/` (Lua),
  `tests/`, `docs/`.
- Build/test with **mise + just** (never Make/Perl): `just check-all` must pass.
- **Never** `unwrap()`/`expect()`/`panic!`/slice-index on packet input or in the
  tick loop — a malformed packet must never crash the server.
- `unsafe` only in `ffi`/`inventory`/`pool32`, each with a `// SAFETY:` invariant.
- No stubs (`TODO`/`FIXME`/`unimplemented!()`). Python is helpers only.
- Always use `uv`, `cargo`, `mise`, `just`. English for code/docs.