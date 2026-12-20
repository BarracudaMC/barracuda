# Plan: Completing the Barracuda engine (Minestom-like) — lighting, blocks, breaking, developer API

## Working model via GitHub (Kilo agents, release channels)

This plan is the GitHub backlog, not a checklist to tick off manually. Rules:

- **Tasks = issues.** Each phase P0–P9 below is an epic issue with `area:*`
  (and `priority:*`) labels. The agent picks it up after the `agent:plan|code|debug`
  label is added or a `@kilo plan|debug|code …` comment appears — the
  `.github/workflows/kilo-agent.yml` workflow runs the Kilo CLI
  (`kilo run --auto`, model from the `KILO_MODEL` variable, default
  `kilo/free`, key from the `KILO_API_KEY` secret). Mode switching is automatic:
  `plan` = analysis only + plan update on branch `plan/issue-<n>`;
  `debug` = reproduce → root cause → minimal fix; `code` = implementation on
  branch `agent/issue-<n>` + PR with `Closes #<n>`.
- **Self-improvement and self-repair:** `.github/workflows/kilo-nightly.yml`
  runs `just check-all` daily plus a marker scan (TODO/stubs/dead code).
  Failure → `agent:debug` issue; new markers → `agent:plan`
  "self-improvement audit" issue. Agents decide per task what to add and what
  to remove/defer — every such decision must land in a PR with justification,
  never silently.
- **Release channels:** branches `dev` (daily development) → `alpha` → `beta` →
  `main` (stable). Promotions only via PRs from the "Promote channel" workflow
  (`dev->alpha`, `alpha->beta`, `beta->main`); merge only with a green
  check-all gate. Tags: `vX.Y.Z` = release (Docker `:latest`), `vX.Y.Z-beta.N`,
  `vX.Y.Z-alpha.N`, `vX.Y.Z-dev.<date>` = prerelease — handled by `release.yml`.
- **Single source of truth for process:** `AGENTS.md` (hard rules), this plan
  (backlog + gates), `scripts/bc-gh-setup` (labels and required repo secrets/vars).
- **Required repository settings** (one-time; `scripts/bc-gh-setup` prints them):
  secret `KILO_API_KEY` (without it the agent workflow politely skips every run),
  optionally variable `KILO_MODEL`, branch protection on `main` requiring check-all.

Phase→epic label mapping: P0→`area:dev-api`, P1→`area:blocks`, P2→`area:lighting`,
P3→`area:blocks`, P4→`area:blocks`+`area:physics`, P5→`area:inventory`, P6/P6.5→
`area:entities`+`area:combat`, P7→`area:dev-api`, P8→`area:persistence`+`area:ci`,
P9→`area:net`+`area:security`. Implementation order = dependency order from the
"Phases" section below; an agent must not start a dependent phase before the
previous one is merged.

## Context and audit (current state)

Working: tokio+azalea-buf net with profiles 767..775, login/config/join verified
with a real 1.21 client, 24-section chunks with paletted containers, region cold
store, AABB physics/collisions, SoA player entities, combat
(damage/knockback/respawn), recipes in the registry, `just check-all` green.

Gaps against the assumptions ("the engine does everything; the dev writes only
gamemode logic in `.luamc`"):

| Area | State | Gap |
|---|---|---|
| Blocks | registry with only air/stone/water; ids are block-ids, not state-ids; `vanilla_defs.luamc` has 8 blocks | no complete block-state registry (1.21: ~24k states), properties, block-entities |
| Light | empty light masks = client treats as full brightness (cheat) | no sky/block light storage or propagation |
| Breaking | dig → instant `break_block` + ack + broadcast; place = always stone | no survival mode: break times, tools, drops, crack animation, creative/survival differences |
| Fluids/block physics | static water (id 8) | no water/lava flow, falling blocks, plants, support rules |
| Inventory | `Inventory` struct + add/remove/count ops, shaped/shapeless/smelting recipes | no client synchronization (windows, hotbar, cursor), no network crafting |
| Entities | players only (SoA); `Archetype` Mob/Item/Projectile and `mob_ai` FSM exist but unwired | no item drops, projectiles, mobs in world/network |
| Plugins/dev API | `main.rs` binary never loads `.luamc`; `Barracuda.schedule_repeating` does not exist (broken `Server.every`); `LuaRuntime::dispatch` builds a proxy for player #1, not the real player; `lua_api` has its own `SharedCtx` disconnected from the listener registry | dev cannot write a playable mode (BedWars/SkyWars/Factions) without hacking the engine |
| World instances | one global `World` | no per-arena instances (Minestom-like multi-world) |
| Player persistence | region cold store for chunks only | no saving of player state/inventory/mode data |

Overarching assumption (from `AGENTS.md`, unchanged): the engine provides
blocks/physics/recipes/combat/inventory/mobs-lite; gamemode logic is exclusively
`.luamc`. Each phase below ends with a gate: unit tests + synthetic client +
`just check-all`; network phases additionally verified with the real 767 client
via Prism (`scripts/bc-client-test`).

## Key decisions (recommendations — to confirm at implementation time)

1. **Block identity**: internally we store canonical *767 state-ids* (`u16` in
   sections unchanged). State tables are generated by script from client data /
   minecraft-data (like `damage_types.rs`) — one generated `block_states.rs`
   file (767) + 767→768..775 translation maps generated the same way. Rejected
   alternative: per-version internal ids = region-save divergence.
2. **Light**: real sky+block nibble arrays per section in `World`, BFS
   propagation with a per-tick ops budget (config), incremental on edits. Sent
   as masks+arrays (not empty masks); light section count = block sections + 2
   (padding top/bottom) per packet format.
3. **Fluids**: simplified water/lava level model (scheduled ticks, level
   propagation, swimming in physics) — no full current simulation. Redstone and
   fire: out of scope for v1 (explicitly in Out of scope).
4. **Instances**: `NetShared` gets a map `instance_id → Instance { world,
   entities, hits }`; default instance `overworld`. Dev API creates instances
   from Lua (`Server.instance(name)`), players are assigned to an instance in
   the listener (chunk streaming and edits only within the player's instance).
5. **Drops**: by default item entities on the ground (physics + pickup); the
   mode may take over drops via the `block_break` event (cancel/modify drops —
   the `hello.luamc` contract).

## Phases (order = dependency order)

### P0 — Plugins actually work in the binary (dev API foundation)
- `main.rs`: plugin directory discovery (`BARRACUDA_PLUGINS_DIR` → `./plugins` →
  `<exe>/../../plugins`), loading `plugins/*.luamc` + `plugins/examples/*.luamc`
  into `LuaRuntime` in the bridge thread, per-file logging (OK/error), startup
  summary; missing directory = loud WARN with the searched paths.
- `lua_api`/PRELUDE: implement `Barracuda.schedule_repeating` and
  `Barracuda.schedule` (pumped from `on_tick`, nominal 50 ms step, timer tables
  in Lua) + test: a 100 ms timer fires 5× after 10 ticks.
- Bridge thread calls `LuaRuntime::tick(50)` every 50 ms next to physics/combat.
- Gate: binary started from a foreign cwd (e.g. `/tmp`) logs loaded plugins;
  `hello.luamc` loads without errors.

### P1 — Complete block and state registry
- Script `scripts/bc-gen-blocks` (existing `bc-*` convention): generates
  `block_states.rs` from minecraft-data 1.21.1 (`blocks.json`: states,
  properties, defaultState) + translation tables per profile 768..775 and a
  regenerated `vanilla_defs.luamc` (all blocks/items by English names).
  Properties computed in the script: solid/transparent/liquid/light/hardness/
  resistance + flags (replaceable, gravity, support-required, flammable) with
  manual overrides in the script for exceptions.
- `BlockRegistry` rewritten onto the generated table (O(1) lookup as today);
  `worldgen` and `encode_vanilla_section` move to canonical state-ids
  (stone=1, water = level-0 water state from the table — not "8").
- Gate: completeness test (state count matches source, every state has props),
  encoder roundtrip on a sample of each palette type.

### P2 — Lighting
- `LightSection` (two 2048-byte nibble arrays) next to block sections in
  `World`; BFS propagation: sky-light from column top (15 until opaque),
  block-light from sources (props.light>0), opacity from the registry; relight
  queue with `light_budget_ops_per_tick` budget in config; block edits queue
  de-lighting and re-lighting of neighbors.
- Chunk packet: real masks+arrays (light sections = n+2), heightmaps
  (motion-blocking computed from highest opaque) instead of empty NBT; empty
  masks only when the whole column is uniform.
- Gate: light value tests (light shaft, torch in a cave, torch→14/13/…),
  packet parsing with our own decoder, real 767 client (no `getNoiseBiome`
  crash, no "too dark" appearance).

### P3 — Block breaking and placing (survival-complete)
- Listener: full dig sequence (start/finish/cancel — today only finish),
  crack-animation broadcast to trackers, break-time enforcement from
  hardness × tool/gamemode multiplier (creative=instant), bedrock unbreakable
  outside creative.
- Drops: per-block drop table (from P1 generated data), item-entity spawns
  (P6) or handover via Lua event with cancel/modify support (the `e.drops`
  contract from `hello.luamc`).
- Placing: held-slot tracking (held-slot packet), placing the item from the
  player's inventory (not "always stone"), replaceable rules (water/grass),
  supports (torch/plant pops when support is removed), ghost-block correction
  (BlockChange to the placer).
- Gate: break-time tests per tool, drops, supports; synthetic client
  dig→drop→pickup; real client: digging/placing without duplication/ghosts.

### P4 — Interactive blocks, fluids, gravity
- Block scheduled ticks in tick step 6: water/lava (levels, player swimming
  in physics, fire-extinguishing out of scope), sand/gravel/concrete-powder
  (falling-block-lite entities), plants/pop-off.
- `use_item_on` interactions per type: doors/trapdoors (state toggle), beds
  (spawn/respawn point — mode logic via event), beds as blocks only;
  buttons/levers/pressure plates (momentary state→scheduled revert);
  chests/furnaces as block-entities-lite with inventory windows (P5); signs
  without chat editing in v1 (block + text via Lua API).
- Gate: scheduled-propagation tests (water floods after N ticks, sand falls),
  door toggling, real-client readiness.

### P5 — Inventory, items, network crafting
- Item registry generated like blocks (P1); full player inventory model in the
  entity registry (hotbar+main+armor+offhand slots as item+count stacks,
  optionally components only max-damage for tools in v1).
- Synchronization: client windows (SetContainerContent/SetCursorItem), click
  handling (pickup/place stack, shift-click transfer, number-key swap),
  held-item sync after bows/inventory changes.
- Crafting: result-preparation packets (2×2 and 3×3) wired to existing
  shaped/shapeless recipes; furnaces (block-entity) with smelting recipes and
  processing time in scheduled ticks.
- Gate: stack-transfer tests, shaped/shapeless/smelting crafting via virtual
  packets; real client crafts and smelts without desync.

### P6 — Non-player entities and complete combat
- Item entities (physics: gravity, collisions, pickup on touch, despawn
  timer), projectiles (arrow/ender-pearl/trident: trajectory, collisions,
  hits), mobs-lite: mob registry in SoA (replaces unwired `Archetype`/`mob_ai`
  — FSM wired into the registry), spawn/despawn to trackers, simple
  target→approach→attack behavior.
- Combat: fall/lava/drowning damage in physics, attack cooldown enforced
  server-side, knockback consistent with existing `resolve_hits`, death →
  respawn screen (packet) instead of teleport-to-spawn in full mode.
- Gate: pickup/despawn tests, projectile trajectories, environmental damage;
  real client picks up drops and throws a pearl.

### P6.5 — Player visibility to each other (audit finding — entirely missing)
- Today: no PlayerInfo/SpawnEntity packets in `protocol.rs`; player movement
  is broadcast as entity teleport to **all** peers with no visibility
  lifecycle — players cannot see each other (the real-client test was
  single-client).
- Add: `PlayerInfoUpdate` (add/remove, per-version profile) on join/range
  entry, player spawn (`AddEntity` 767+: type=player, uuid, position,
  rotation), movement broadcast **only to tracked pairs** (existing
  `tracked_pairs` from tick step 4 — the listener does not use it today),
  despawn on range exit/disconnect; spawn ordering on join (info for everyone
  in range → spawns).
- Gate: two synthetic clients see each other (spawn received, movement
  received, despawn on leave); real client ×2 (second via synthetic or second
  instance) sees the player.

### P7 — Dev API (gamemode-logic-only) + instances (acceptance: BedWars/SkyWars/Factions)
- Single source of truth: merge `lua_api::SharedCtx` with the listener registry
  (player proxies operate on real players from `NetShared`, not a separate
  list); `LuaRuntime::dispatch` gets a real proxy/event payload
  (join/leave/death/block_break/block_place/item_pickup/chat/command/
  entity_interact), events cancellable.
- Chat: `chat_message` → dispatch to Lua (`Server.command` commands, chat to
  the mode or default broadcast), without breaking the signed-chat format of
  767+.
- Lua→network emit bridge (entirely missing today): `Barracuda.emit(...)`
  queue drained in the bridge thread into real per-profile packets —
  `Server.broadcast/say/title/actionbar` (system message/title/actionbar),
  `Server.set_block` (BlockChange), `Server.spawn_mob` (P6 spawn),
  bossbar/scoreboard (clientbound packets), `Server.players()` (query returns
  the real list from the registry). Without this, `Server.broadcast` from
  `hello.luamc` writes only inside Lua.
- World time: SetTime packet + time advancement in the engine tick (100 game
  ticks = full cycle), Lua API `Server.time()`/`Server.set_time(t)`; time
  commands in example modes need no Rust changes.
- Network niceties along the way: client view-distance from ClientInformation
  (instead of server config only), feeding the `anticheat` module with
  movement samples from the listener (rules exist, nobody feeds them today),
  update-tags packet from generated vanilla tags (empty today — the client
  works, but client-side tag mechanics are limited).
- Instances: `Server.instance(name)` from Lua creates an isolated
  `World`+registry; the listener routes chunk streaming/edits/physics per
  player instance; moving a player between instances = Lua API (lobby→arena).
- World API for devs: `set_block`/`get_block` (bulk paste of simple shapes),
  teleport, gamemode, inventory (give/clear), teams as plain Lua tables +
  helpers in `plugins/lib` (the result needs no Rust changes).
- Acceptance: an example mode in `plugins/examples/` (minimal BedWars arena:
  2 bases, beds as special blocks, respawn, frag counter) written **exclusively**
  in `.luamc` on the public API — criterion: works from `just run` without
  touching `crates/`.
- Gate: E2E test of a synthetic client playing the arena
  (join→bridge building→bed destruction→respawn), real client plays the arena
  manually per checklist.

### P9 — Final-audit additions (multiplayer completion + hardening)
Found by code verification after P0–P8 were written; none requires changing
the decisions above.
- **Player limit and connection limits**: `max_players` is today only printed
  into status/join packets — the listener accepts without a limit. Add login
  rejection at a full server (login disconnect "server full", reason per
  profile), per-IP connection/transport limits, and enforcement of the
  `entity_budget` config (a dead knob today: mob/entity caps in the registry,
  degrade instead of OOM when exceeded).
- **Player spawn on the surface**: today hard-coded `(0, 64, 0)` regardless of
  terrain. Compute from `World` (terrain_top + 2 for the instance spawn
  column, fallback 64); instance spawn point configurable from Lua
  (`Server.spawn_point`).
- **Respawn flow**: add the `client_command` packet id (PERFORM_RESPAWN) to
  `protocol_ids` and handle it in the listener (missing today — dead death
  screen on a real client); Respawn packet per profile (dimension copy)
  instead of a bare teleport; death screen with death reason.
- **Step-assist and movement states**: physics has no 0.6 auto-step — add
  step-assist (stairs/slabs without jumping) in `physics`, sync sprint/sneak
  from the `entity_action` packet (speed + animations for trackers), fall
  damage computed from velocity at landing (ties into P6).
- **World time and weather**: SetTime/ChangeDifficulty/GameState packets
  (weather: clear/rain/thunder) per profile; time advancement in tick; Lua API
  `Server.time()/set_time/weather()` (extends P7).
- **Dev packets in the emit bridge (P7)**: additionally sound (`sound_effect`),
  particle (`level_event`/particles), teams (`SetPlayerTeam` — BedWars/Factions
  colors), tab-list header/footer; builders per profile in `protocol.rs`.
- **Online-mode (decision)**: v1 stays offline-only (no Mojang encryption/auth —
  consistent with the earlier removal of azalea-protocol default-features).
  Online-mode is a separate future phase (session key + hasJoined), explicitly
  out of scope here.
- Gate: limit tests (full server rejects, entity budget trims mob spawns),
  synthetic step-assist on stairs, respawn on a real client.

### P8 — Persistence and closing
- World saving: dirty-section flush to the region store exists — wire saving
  on shutdown and loading at startup (region → sections), world path in config.
- Player/mode data: generic Lua storage (`Barracuda.store_get/set` to a JSON
  file per key in the world data directory), respawn point + inventory saved
  automatically per instance.
- Closing: remove the flat debug flag (already removed during fixes), dead
  `net/conn.rs`, documentation (`AGENTS.md`, `docs/architecture.md`,
  `plugins/README` with the dev API), 1500/4000 soak on target VMs as a
  separate acceptance step (non-blocking for phase merges).

## Supplementary audit #2 (code verification — assigned to phases)
- **Lua sandbox is fiction** (P0, before any public run): `Actor::new` uses
  `Lua::new()` with the full standard library — plugins have `io`/`os`
  (command execution on the host). Remove `io`/`os`/`debug` from `Lua`
  (`Lua::new_with` + `require` restricted to `plugins/lib`), keep the memory
  limit and instruction quota (already present). Test: a script trying
  `os.execute`/`io.open` gets an error, `Server.*` works.
- **No signal handling** (P8): no `ctrl_c` in the binary or server — shutdown
  = process kill, without world flush (the P8 flush is dead without a signal).
  Add `tokio::signal::ctrl_c` → stop flag → tick() region flush → bridge exit.
- **Knockback never reaches the client** (P6): `resolve_hits` sets velocity in
  the registry, but the client is authoritative for its own movement — no
  SetEntityMotion packet. Add a per-profile motion builder + delivery to the
  victim; likewise position correction on server-physics vs client divergence
  (teleport sync, anti-rubberband).
- **Player abilities** (P3/P6): no SetPlayerAbilities packet and no flying
  mode — creative/spectator in the dev API need `allow_flying/flying` +
  gravity off in physics for flyers; gamemode from Lua (`Player:gamemode`)
  must send abilities + possibly a respawn packet.
- **Worldgen content** (P1/P2): only a noise heightmap + `biome_at`; no ores,
  caves, trees, structures. After P1 (full states), add ore veins, simple
  caves (3D noise/worms), biome trees — in `worldgen` on the new state ids,
  with a deterministic seed (existing determinism tests).
- **Entity metadata and equipment** (P6.5): SetEntityMetadata packet (pose:
  crouching, sleeping, swimming) and SetEquipment for visible players/mobs —
  without them others cannot see held items or sneak/swim poses.
- **Connection timeouts** (P9): no read-timeout in the listener — a dead
  connection hangs forever (every packet resets the activity counter). Add a
  kick after >30 s of silence (keep-alive responses count as activity).
- **Profile and client-test reusability** (P8): the real-client test script
  now lives in the repo as `scripts/bc-client-test` (copied from the local
  Prism test setup, classpath generation from Prism as before); document the
  procedure for adding a new profile (download minecraft-data → regenerate
  `protocol_ids.rs` → roundtrip tests) so 26.2+ needs no archaeology.
- **SO_REUSEPORT** (P8, optional): `TcpListener::bind` without socket2
  reuse_port — needed only with multiple listening sockets on one port
  (future sharding); with a single listener today it is irrelevant, keep as
  a note.

## Supplementary audit #3 (server operations and product closure)
- **Dashboard status** (P8): `web/` polls `./status.json`, which nobody
  generates (404 at runtime). Add a minimal HTTP endpoint in the binary (std
  thread, separate port from config, zero new deps): JSON with player count
  (registry), tick, protocol versions, uptime; dashboard unchanged in web.
- **Whitelist / ops / bans** (P8): no files or login checks.
  `whitelist.json` (UUID→name; empty list = everyone allowed, vanilla-style
  with `white-list=false`), `ops.json` (permission levels for admin commands),
  `banned-players.json` (reason/expiry) — checked at listener login before
  join, reloaded at startup.
- **Server console** (P8): no stdin handling. Console thread in the binary:
  `stop`, `save-all` (region flush), `list`, `tps`, `seed`; player commands
  via Lua separately in P7. RCON explicitly out of scope.
- **World border and gamerules** (P7): world-border packet (settable from
  Lua: center/size/speed) + movement clamping in physics; server-side flags
  `keepInventory`, `doDaylightCycle`, `doMobSpawning` consumed by P5–P7
  systems (server-only flags — the MP protocol does not send them to clients).
- **Resource pack push** (P7, optional): config `resource_pack_push` packet
  (URL+hash) from Lua `Server.resource_pack(url, hash, required)`; client
  response consumed, kick only when `required`.
- **Velocity/BungeeCord forwarding** (decision — see question 6): post-v1.
  Offline-only direct connections in v1 (consistent with the online-mode
  decision from audit #2); forwarding (HMAC + velocity:player_info at login)
  as a separate future phase when a server network is needed.
- **Recipe book** (P5): unlock-recipes packet after login for recipes in the
  engine registry (otherwise the client recipe book is empty despite working
  crafting).
- **Spawn pre-generation** (P8): at startup generate chunks in the instance
  spawn radius so the first join does not pay generation cost under the lock.

## Validation (every phase)
1. `cargo test -p server` (unit tests for new systems, patterns like the
   existing light/propagation tests).
2. `just check-all` green (fmt/clippy-deny/test/security).
3. Network: synthetic join/dig/place soak (`BC_SOAK_CLIENTS`, `BC_JOIN_CLIENTS`)
   + real 767 client via `scripts/bc-client-test` (log without
   `Failed to handle`/`disconnect`).
4. P7 criterion: no changes in `crates/` needed to run the example mode.
5. Builder roundtrips for every profile 767..775 (ids + join/chunk/movement
   layouts parsed by our own decoder per epoch) — full coverage exists only
   for 767 today.

## Risks
- State-id translation between profiles (768+ added blocks → shifts):
  mitigation = generated maps per profile + roundtrip test per profile.
- Relight cost on large edits: mitigation = per-tick budget + queue (light
  catches up over ticks, clients see a momentary inaccuracy like in vanilla).
- `SharedCtx` divergence between lua_api and the listener registry:
  mitigation in P7 by merging onto one shared `Arc` (single source of truth,
  no parallel player lists).
- World-lock contention at join (building 169 chunks × 24 sections under
  `tokio::Mutex<World>`): at mass joins this serializes everyone — from
  P2/P3 do encoding outside the lock (Arc section clones / snapshot under
  lock, serialization after release), measure with the 250-full-join soak
  before/after.

## Open questions (adopted recommendations, reversible)
1. State-id translation 767↔profile on the wire (recommendation: yes,
   canonical 767 internally).
2. Redstone/fire in v1? (recommendation: no — explicit out-of-scope; the
   event API will handle them when they arrive).
3. Tools/digging: drops as entities (recommendation: yes, vanilla-style) vs
   straight into inventory (the mode may take over via event).
4. Player persistence automatic or Lua-API only? (recommendation: position/HP/
   inventory automatic, mode data via `store_*`).
5. Online-mode (Mojang auth + encryption)? (recommendation: not in v1 —
   offline-only; add as a future phase when public servers are needed).
6. Velocity/BungeeCord forwarding in v1? (recommendation: no — post-v1
   separate phase; v1 is direct offline connections).

## Out of scope
Redstone, fire and chain explosions (TNT as an interactive block may enter in
P4 only as entity ignition without fire propagation), full mob AI (mobs-lite
only), map editors, plugin marketplace, cross-version proxy (profiles handle
767..775 natively, 26.2+ best-effort on the 775 profile), online-mode
auth/encryption (offline-only in v1 — P9 decision), Velocity/BungeeCord
forwarding (post-v1), RCON, advancement synchronization (the client works
with an empty list; a dev API may come later).
