# Contributing to Barracuda

Thanks for contributing! Barracuda is AGPL-3.0. This is a polyglot monorepo
(Rust + C + Java + Python + TypeScript + Lua).

## Getting started

1. Fork the repo and create a branch.
2. Install the pinned toolchain: `mise install`.
3. Sync dependencies and build: `just setup && just build`.
4. Run the full gate suite: `just check-all` (must be green).
5. Open a PR using the template.

## Layout

| Path | Language | Purpose |
|------|----------|---------|
| `crates/` | Rust | Cargo workspace (server, protocol, nbt, world, ffi) |
| `native/` | C | bare-metal core (CMake) |
| `launcher/` | Java | launcher / JNA bridge |
| `scripts/` | Python 3.12+ | developer helpers, codegen, automation |
| `web/` | TypeScript | admin / status dashboard |
| `plugins/` | Lua | gameplay scripting runtime + examples |
| `tests/` | — | protocol, fuzz, integration tests |
| `docs/` | — | architecture, protocol matrix, FFI boundaries |

## Code rules

- **No stubs**: no `TODO`/`FIXME`/`unimplemented!()`/`todo!()`/empty functions.
- **No panics on input**: never `unwrap()`/`expect()`/`panic!`/slice-index in
  packet parsing or the tick loop — a malformed packet must never crash the server.
- **Memory safety**: every network byte op is bounds-checked; C is valgrind-clean.
- **`unsafe`**: only in `ffi`/`inventory`/`pool32`, each block documented with a
  `// SAFETY:` invariant.
- **English** for code, comments, docs and diagrams.
- **Python** in `scripts/` is for developer helpers/automation only — never core runtime.
- Compile after each change; fix all warnings.

## Commit style

Use [Conventional Commits](https://www.conventionalcommits.org/):
`area: short imperative summary` (e.g. `engine: add chunk serialization`).
A `!` or `BREAKING CHANGE:` footer marks a breaking change. Reference issues with
`Fixes #123`.

## Adding a protocol event

1. Add the event to `protocol/protocol_1_21.json`.
2. Regenerate with `uv run bc-proto-gen` (emits `protocol.h` + LSP schema).
3. Add the Rust variant in `crates/server/src/events.rs`.
4. Use `Server.on("<event>", ...)` in a `.luamc` file.

## Adding a developer helper

Put it in `scripts/barracuda_scripts/`, register a `bc-*` entry point in
`pyproject.toml`, add a test in `scripts/tests/`, and keep it standard-library only.

## Review

CI must pass (build, test, lint, security). Two approvals for security-sensitive
changes (see `CODEOWNERS`). By contributing you agree your code is AGPL-3.0.

### AI triage (advisory)

Every PR is automatically scored by an AI reviewer (`.github/workflows/ai-triage.yml`,
free via GitHub Models). It posts a verdict and a label:

- `ai-approved` — worth merging, a maintainer will take a look.
- `ai-changes-needed` — fix the listed items and push an update.
- `ai-rejected` — out of scope or violates the hard rules; a maintainer explains.

The AI is **advisory only** — a human maintainer always makes the final call.
Everyone is welcome to contribute; the AI just helps triage the queue faster.