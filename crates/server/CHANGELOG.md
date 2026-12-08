# Changelog

## [0.2.0](https://github.com/BarracudaMC/barracuda/compare/v0.1.0...v0.2.0) (2026-12-08)


### Features

* async tokio server + package publishing (phase 0/1) ([da504a6](https://github.com/BarracudaMC/barracuda/commit/da504a6a90eed79180e66acc4a664a81338dd5c2))
* **gamemode:** vanilla modes only (survival/creative/adventure/spectator); custom modes from .luamc ([c94b262](https://github.com/BarracudaMC/barracuda/commit/c94b2627db2eb0b2ca8f7fa3a28ca26a75e46665))
* low-bandwidth network + multi-gamemode engine ([fdc871a](https://github.com/BarracudaMC/barracuda/commit/fdc871a6563ca51f71c3aae0f9c62104123e7f12))
* **protocol:** complete 1.21 join — full NBT tags, registries (dimension_type/biome/damage_type), codec, update tags ([d4a8aea](https://github.com/BarracudaMC/barracuda/commit/d4a8aea27f9a4b329d48c4259c9b7dc90acd7328))
* **protocol:** full 1.21 login — configuration phase (registries + finish), vanilla join/chunk, dimension codec NBT ([62f5918](https://github.com/BarracudaMC/barracuda/commit/62f59187df92591e85347f34ea1694867fbcce27))


### Bug Fixes

* clippy (no indexing/panic) in gamemode default + mode command ([803bb1e](https://github.com/BarracudaMC/barracuda/commit/803bb1ef42536abac770f4d25b2de3425aad2c62))
* production hardening — memory safety, concurrency, protocol, build ([ea221d0](https://github.com/BarracudaMC/barracuda/commit/ea221d0eed01d4774233137c8a10cd28d1cbc54c))
* **protocol:** Join Game clientbound id 0x26 -&gt; 0x2B for 1.21 (client DecoderException: Unknown packet id 38) ([a168d82](https://github.com/BarracudaMC/barracuda/commit/a168d82ac4f38a38de88f0f805f81eaefb0adb2d))
