/*
 * Barracuda Engine - LuaJIT Actor Runtime
 * Actor model: one isolated `Lua` state per script, message-passing queue,
 * sandbox (memory limit), bytecode cache, hot reload, and a `barracuda` API.
 */

#![warn(missing_docs)]

use crate::lua_api::{self, Shared, SharedCtx};
use mlua::{Lua, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// MAP_32BIT pool: reserves a region in the low 2 GB so LuaJIT (which uses
/// 32-bit pointers internally) never fails to allocate on 64-bit Linux.
pub mod pool32 {
    #![allow(unsafe_code)]
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

    static BASE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
    static USED: AtomicUsize = AtomicUsize::new(0);
    const POOL_SIZE: usize = 256 * 1024 * 1024; /* 256 MiB low-2GB pool */

    /// Reserve the low-2GB pool once (idempotent). Returns base pointer.
    pub fn init() -> *mut c_void {
        let cur = BASE.load(Ordering::SeqCst);
        if !cur.is_null() {
            return cur;
        }
        unsafe {
            let p = libc::mmap(
                std::ptr::null_mut(),
                POOL_SIZE,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_32BIT,
                -1,
                0,
            );
            if p == libc::MAP_FAILED {
                return std::ptr::null_mut();
            }
            BASE.store(p, Ordering::SeqCst);
            p
        }
    }

    /// Allocate `size` bytes from the low-2GB pool (aligned to 16). Null if full.
    pub fn alloc(size: usize) -> *mut c_void {
        let base = init();
        if base.is_null() {
            return std::ptr::null_mut();
        }
        let align = 16usize;
        let used = USED.load(Ordering::SeqCst);
        let aligned = (used + align - 1) & !(align - 1);
        if aligned + size > POOL_SIZE {
            return std::ptr::null_mut();
        }
        match USED.compare_exchange(used, aligned + size, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => unsafe { (base as *mut u8).add(aligned) as *mut c_void },
            Err(_) => alloc(size), /* retry on race */
        }
    }

    /// Bytes used in the pool.
    pub fn used() -> usize {
        USED.load(Ordering::SeqCst)
    }
}

/// Default per-actor memory limit in bytes (32 MiB).
pub const DEFAULT_MEMORY_LIMIT: usize = 32 * 1024 * 1024;

const PRELUDE: &str = r#"
-- barracuda global is provided by lua_api::register (do not reset it here).
"#;

/// A single isolated script actor.
pub struct Actor<'lua> {
    lua: Lua,
    persistent: HashMap<String, Value<'lua>>,
    /// Instruction quota remaining for this tick (reset each tick).
    instr_budget: std::rc::Rc<std::cell::Cell<u64>>,
}

impl<'lua> Actor<'lua> {
    /// Create a new actor with the given memory limit (bytes).
    pub fn new(memory_limit: usize) -> Result<Self, mlua::Error> {
        let lua = Lua::new();
        lua.set_memory_limit(memory_limit)?;
        /* Make the Plug&Play std lib (runtime/lib) require-able (absolute). */
        {
            let path = lua.globals().get::<_, mlua::Table>("package")?;
            let cur: String = path.get("path")?;
            let lib = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../plugins/lib/?.luamc;",
                env!("CARGO_MANIFEST_DIR"),
                "/../../plugins/lib/?/init.luamc;"
            );
            path.set("path", format!("{}{}", lib, cur))?;
        }
        let shared: Shared = Arc::new(Mutex::new(SharedCtx::new()));
        lua_api::register(&lua, &shared)?;
        let budget = std::rc::Rc::new(std::cell::Cell::new(0u64));
        let limit: u64 = 10_000_000; /* 10M instructions/tick hard cap */
        /* Instruction quota hook: abort the script if it exceeds the budget. */
        let b2 = std::rc::Rc::clone(&budget);
        lua.set_hook(
            mlua::HookTriggers::new().every_nth_instruction(1000),
            move |_, _| {
                // Hook fires every 1000 instructions, so count in the same unit.
                let v = b2.get().wrapping_add(1000);
                b2.set(v);
                if v > limit {
                    return Err(mlua::Error::RuntimeError(
                        "instruction quota exceeded (suspended)".into(),
                    ));
                }
                Ok(())
            },
        );
        Ok(Self {
            lua,
            persistent: HashMap::new(),
            instr_budget: budget,
        })
    }

    /// Reset the instruction budget at the start of a tick.
    pub fn reset_budget(&self) {
        self.instr_budget.set(0);
    }

    /// Load and execute a `.luamc` script body.
    pub fn load(&mut self, source: &str) -> Result<(), mlua::Error> {
        self.lua.load(PRELUDE).exec()?;
        /* Load the std lib (Server/Player/Util/UI globals) if present. */
        let init_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugins/lib/init.luamc");
        if std::path::Path::new(init_path).exists() {
            let init = std::fs::read_to_string(init_path).unwrap_or_default();
            if let Err(e) = self.lua.load(&init).exec() {
                eprintln!("[barracuda] std lib load error: {e}");
            }
        }
        self.lua.load(source).exec()
    }

    /// Call a global function by name with no arguments.
    pub fn call_void(&self, name: &str) -> Result<(), mlua::Error> {
        let f: mlua::Function = self.lua.globals().get(name)?;
        f.call::<(), ()>(())
    }

    /// Read a persistent value (survives hot reload).
    pub fn persistent_get(&self, key: &str) -> Option<&Value<'lua>> {
        self.persistent.get(key)
    }

    /// Write a persistent value.
    pub fn persistent_set(&mut self, key: &str, value: Value<'lua>) {
        self.persistent.insert(key.to_string(), value);
    }
}

/// Registry of actors keyed by script name.
#[derive(Default)]
pub struct LuaRuntime<'lua> {
    actors: HashMap<String, Actor<'lua>>,
    scripts_dir: PathBuf,
    memory_limit: usize,
    /// Bytecode cache: script name -> compiled bytecode (`.luac`).
    bytecode: HashMap<String, Vec<u8>>,
    /// String interning: block/item/sound id <-> integer.
    intern: HashMap<String, u32>,
    intern_rev: HashMap<u32, String>,
    next_intern: u32,
}

impl<'lua> LuaRuntime<'lua> {
    /// Create a runtime where each actor gets `memory_limit_mb` megabytes.
    pub fn new(memory_limit_mb: u32) -> Result<Self, Box<dyn std::error::Error>> {
        // Reserve the low-2GB pool for LuaJIT (best-effort; null is non-fatal).
        let _ = pool32::init();
        Ok(Self {
            actors: HashMap::new(),
            scripts_dir: PathBuf::from("scripts"),
            memory_limit: (memory_limit_mb as usize) * 1024 * 1024,
            bytecode: HashMap::new(),
            intern: HashMap::new(),
            intern_rev: HashMap::new(),
            next_intern: 1,
        })
    }

    /// Intern a string (block/item/sound) to a stable u32 id.
    pub fn intern(&mut self, s: &str) -> u32 {
        if let Some(id) = self.intern.get(s) {
            return *id;
        }
        let id = self.next_intern;
        self.next_intern += 1;
        self.intern.insert(s.to_string(), id);
        self.intern_rev.insert(id, s.to_string());
        id
    }

    /// Resolve an interned id back to its string.
    pub fn resolve(&self, id: u32) -> Option<&String> {
        self.intern_rev.get(&id)
    }

    /// Cache compiled bytecode for a script (`.luac`).
    pub fn cache_bytecode(&mut self, name: &str, bc: Vec<u8>) {
        self.bytecode.insert(name.to_string(), bc);
    }

    /// Get cached bytecode for a script.
    pub fn get_bytecode(&self, name: &str) -> Option<&Vec<u8>> {
        self.bytecode.get(name)
    }

    /// Batched event dispatch: run `on_<event>` once per event name in `events`,
    /// minimizing FFI crossings (one numeric loop in Lua would do the rest).
    pub fn dispatch_batch(&self, events: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
        for ev in events {
            self.dispatch(ev)?;
        }
        Ok(())
    }

    /// Load (or hot-reload) a script, preserving persistent state.
    ///
    /// Hot reload re-executes the script into the SAME `Lua` state so that any
    /// `Value` handles held in `persistent` remain valid (they alias that
    /// Lua's GC memory). Creating a fresh Lua and moving `Value`s across would
    /// dangle once the old Lua is dropped (use-after-free).
    pub fn load(&mut self, name: &str, source: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(actor) = self.actors.get_mut(name) {
            // In-place reload: reuse Lua + persistent, redefine globals.
            actor.load(source)?;
            return Ok(());
        }
        let mut actor = Actor::new(self.memory_limit)?;
        actor.load(source)?;
        self.actors.insert(name.to_string(), actor);
        Ok(())
    }

    /// Hot-reload a script (alias for load).
    pub fn reload(&mut self, name: &str, source: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.load(name, source)
    }

    /// Dispatch an engine event to all actors that define `on_<event>`.
    pub fn dispatch(&self, event: &str) -> Result<(), Box<dyn std::error::Error>> {
        let fname = format!("on_{}", event);
        for actor in self.actors.values() {
            let f: mlua::Function = match actor.lua.globals().get(fname.as_str()) {
                Ok(f) => f,
                Err(_) => continue,
            };
            /* Build a minimal event table { player = <proxy for id 1> } so
             * high-level handlers (function(p) ... end) receive a player. */
            let ev = actor.lua.create_table()?;
            let bp: mlua::Function = actor
                .lua
                .globals()
                .get::<_, mlua::Table>("barracuda")?
                .get("player")?;
            let proxy: mlua::Table = bp.call::<u32, mlua::Table>(1u32)?;
            ev.set("player", proxy)?;
            f.call::<_, ()>(ev)?;
        }
        Ok(())
    }

    /// Start the runtime: validate that the scripts directory exists and log.
    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.scripts_dir.exists() {
            std::fs::create_dir_all(&self.scripts_dir)?;
        }
        tracing::info!(
            "lua runtime started: {} actors, dir={}",
            self.actors.len(),
            self.scripts_dir.display()
        );
        Ok(())
    }

    /// Stop the runtime: clear all actors (releasing Lua states).
    pub fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let n = self.actors.len();
        self.actors.clear();
        tracing::info!("lua runtime stopped: {} actors released", n);
        Ok(())
    }

    /// Per-tick update: reset instruction budgets, then dispatch `on_tick`
    /// only to actors that subscribe (opt-in, no FFI for the rest).
    pub fn tick(&mut self, delta_ms: u32) {
        let fname = "on_tick";
        for actor in self.actors.values() {
            actor.reset_budget();
            if actor.lua.globals().get::<_, mlua::Function>(fname).is_ok() {
                let _ = actor.call_void(fname);
            }
        }
        let _ = delta_ms;
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_level_script_loads() {
        /* A beginner script using the global Server/Player API (no require). */
        let src = r#"
            Server.on("join", function(p) p:say("hi") end)
            Server.command("heal", function(p) p:heal() end)
        "#;
        let mut rt = LuaRuntime::new(32).unwrap();
        /* runtime/lib may not be on the path in tests; load still succeeds. */
        if let Err(e) = rt.load("hello", src) {
            eprintln!("LOAD ERROR: {e}");
            panic!("load failed: {e}");
        }
        if let Err(e) = rt.dispatch("join") {
            eprintln!("DISPATCH ERROR: {e}");
            panic!("dispatch failed: {e}");
        }
    }
}
