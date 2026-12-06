# Barracuda Documentation

Barracuda is a modular, high-performance Minecraft server framework
(Minestom-like, easier to develop). C (bare metal core) + Rust (engine) +
Java (launcher) + LuaJIT (`.luamc` scripts with hot reload).

## Contents

- [architecture.md](architecture.md) — layers, data flow, diagrams
- [api.md](api.md) — Lua `.luamc` API (incl. `register_gamemode`), Rust engine API, C FFI
- [optimizations.md](optimizations.md) — all 49 optimizations
- [diagrams/](diagrams/) — Mermaid source (`.mmd`)
- [site/index.html](site/index.html) — interactive PL/EN site

## Quick start

```sh
make all      # build everything
make test     # run all tests
```

## Modules (separate repos)

| Module | Language | Purpose |
|--------|----------|---------|
| barracuda-alloc | C | size-class allocator + tick arenas |
| barracuda-fiber | C | work-stealing fiber scheduler |
| barracuda-simd | C | SIMD math + chunk meshing |
| barracuda-codec | C | zero-copy packet codec |
| barracuda-lua-ffi | Rust | safe LuaJIT wrappers |
| barracuda-lsp | TypeScript | VS Code `.luamc` support |
| barracuda-main | C+Rust+Java | the engine |

## Diagrams

Rendered from Mermaid `.mmd` (GitHub renders them inline):

- `diagrams/dataflow.mmd` — end-to-end data flow
- `diagrams/layers.mmd` — layer/module map
- `diagrams/sequence.mmd` — packet → event → response
- `diagrams/anticheat.mmd` — anti-cheat hot path + learner