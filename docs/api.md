# API

## Lua (`.luamc`)

A `.luamc` script is an event-driven actor with an isolated LuaJIT state.

### Lifecycle

```lua
function on_load(ctx) end   -- ctx: { script_path, config, persistent }
function on_unload() end
function on_tick(delta_ms) end
```

### Events

Register `on_<event>` handlers. Categories: `player.*`, `block.*`,
`entity.*`, `world.*`, `server.*`, `network.*`, `chat.*`, `ac.*` (868+).

```lua
function on_player_join(event)
    event.player:send_message("Welcome!")
end

function on_block_break(event)
    if event.cancel then return end
    event.drops = { Barracuda.item("diamond", { count = 1 }) }
end
```

### `Barracuda` / `barracuda` global

Both `Barracuda` and `barracuda` refer to the same table.

| Function | Description |
|----------|-------------|
| `Barracuda.on(name, fn)` | register custom event |
| `Barracuda.emit(name, data)` | async fire-and-forget |
| `Barracuda.emit_sync(name, data)` | wait all handlers |
| `Barracuda.log(level, msg)` | structured log |
| `Barracuda.schedule(ms, fn)` | one-shot timer |
| `Barracuda.schedule_repeating(ms, fn)` | repeating timer |
| `Barracuda.item(id, {count, nbt})` | create ItemStack |
| `Barracuda.register_gamemode(name, opts)` | register a custom gamemode → id |
| `Barracuda.gamemodes()` | list registered mode names |
| `Barracuda.config` / `.persistent` | config / KV store |

### Gamemodes

We ship the four vanilla modes — `survival`, `creative`, `adventure`,
`spectator`. Players script custom modes (bedwars, guilds, ...) in `.luamc`;
no engine changes needed:

```lua
local BedWars = require("BedWars")
BedWars.enable()   -- calls barracuda.register_gamemode("bedwars", {...})
```

`register_gamemode(name, opts)` accepts a mechanics table (all optional,
defaults shown):

```lua
barracuda.register_gamemode("bedwars", {
    pvp = true, pve = false, creative = false,
    keep_inventory = false, hunger = false, flight = false, spectator = false,
})
```

Mechanics flags are the single source of truth the engine reads for
combat, hunger, flight and inventory. Assign a mode on join with
`gamemode_default` (config) or switch with `/mode <name>`.

### Player / Entity / World proxies

`player:name() uuid() position() teleport() send_message() health() gamemode() inventory()`;
`entity:type() position() velocity() remove()`;
`world:get_block() set_block() spawn_entity() players_in_radius()`.

### Plug&Play (`require("init")`)

```lua
local V = require("init")
V.VanillaPhysics.enable()          -- drops, chests, recipes
V.CombatPresets.use("1.8_pvp")     -- or "1.21_modern"
V.Defs.Block.DIAMOND_ORE           -- named constants
```

## Rust engine

```rust
pub struct BarracudaEngine { config, network, world, entities, events, lua, plugins, tick, anticheat }
BarracudaEngine::new(config) / start() / stop() / tick(delta_ms)
register_plugin(Box<dyn Plugin>)
```

`Plugin` trait: `name`, `on_load`, `on_enable`, `on_disable`, `on_event`.

### Gamemodes (`gamemode` module)

```rust
pub struct Mechanics { pvp, pve, creative, keep_inventory, hunger, flight, spectator }
pub struct Gamemode { name, id, mechanics }
pub struct GamemodeManager { .. }
GamemodeManager::with_defaults()          // survival/creative/adventure/spectator
manager.register("bedwars", mechanics)    // runtime custom mode → id
manager.get(name) / default_mode() / mechanics(name) / names()
```

### Network (low bandwidth)

```rust
Server::new(bind, motd, max_players, chunk_cache, stop)
    .with_compression(256)        // zlib frames ≥ N bytes (0 = off)
    .with_gamemodes("survival")   // enable multi-mode network
```

Config (`server.toml`):

```toml
[network]
compression_threshold = 256   # 0 = disable
batch_packets = true
gamemodes_enabled = true
gamemode_default = "survival"
```

## C FFI (core)

- Allocator: `bc_alloc_create/destroy`, `bc_alloc/alloc_zeroed/free`,
  `bc_tick_arena_*`, `bc_frame_arena_*`.
- Scheduler: `bc_scheduler_create`, `bc_fiber_spawn/yield/sleep/join`.
- Math: `bc_vec3_*`, `bc_aabb_*`, `bc_mesh_generate`, `bc_player_soa_*`.
- Codec: `bc_packet_*`, `bc_write/read_varint|uuid|vec3|bytes|string`,
  `bc_read_string_copy` (safe), `bc_compress/decompress` (Zstd/LZ4).
- Net: `bc_net_create/accept`, `bc_net_send_zc`, `bc_net_register_buffers`,
  `bc_batch_*`, `bc_net_cork_enable/disable`.
- World: `bc_world_*` (CoW chunks), `bc_palette_compress/decompress`,
  `bc_chunk_cache_*`, `bc_spatial_*`, `bc_fast_aabb_collides`.
- Registry: `bc_block_flags/is_solid/is_liquid/is_ladder/is_ice/is_stairs`.
- AntiCheat: `bc_ac_create/feed/eval`.

All network byte ops are bounds-checked; Rust forbids `unsafe` (except the
MAP_32BIT mmap pool).