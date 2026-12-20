//! Module system (Pumpkin-inspired).
//! Every vanilla block, item, entity, AI goal, and mechanic is a `Module`.
//! Gamemodes attach modules; developers write only `.luamc` logic.

use crate::events::EventBus;
use std::collections::HashMap;
use std::fmt::Write;

/// Context passed to a module when it is enabled.
pub struct ModuleCtx;

impl ModuleCtx {
    pub fn new() -> Self {
        Self
    }
}

/// The Module trait: every content module implements this.
pub trait Module: Send + Sync {
    fn id(&self) -> &str;
    fn version(&self) -> u32 { 1 }
    fn dependencies(&self) -> Vec<&str> { Vec::new() }
    fn on_enable(&self, _ctx: &ModuleCtx) -> Result<(), ModuleError> { Ok(()) }
    fn on_disable(&self, _ctx: &ModuleCtx) {}
    fn register_blocks(&self, _registry: &mut BlockRegistry) {}
    fn register_items(&self, _registry: &mut ItemRegistry) {}
    fn register_entities(&self, _registry: &mut EntityRegistry) {}
    fn register_ai_goals(&self, _registry: &mut AiGoalRegistry) {}
    fn register_mechanics(&self, _registry: &mut MechanicRegistry) {}
    fn register_events(&self, _bus: &mut EventBus) {}
    fn register_commands(&self, _dispatcher: &mut CommandDispatcher) {}
}

/// Module registry for blocks.
pub struct BlockRegistry {
    blocks: HashMap<String, u16>,
    next_id: u16,
}

impl BlockRegistry {
    pub fn new() -> Self {
        Self {
            blocks: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn register(&mut self, name: &str) -> u16 {
        let id = self.next_id;
        self.next_id += 1;
        self.blocks.insert(name.to_string(), id);
        id
    }

    pub fn get(&self, name: &str) -> Option<&u16> {
        self.blocks.get(name)
    }
}

/// Module registry for items.
pub struct ItemRegistry {
    items: HashMap<String, u16>,
    next_id: u16,
}

impl ItemRegistry {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn register(&mut self, name: &str) -> u16 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.insert(name.to_string(), id);
        id
    }

    pub fn get(&self, name: &str) -> Option<&u16> {
        self.items.get(name)
    }
}

/// Module registry for entities.
pub struct EntityRegistry {
    entities: HashMap<String, u32>,
    next_id: u32,
}

impl EntityRegistry {
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn register(&mut self, name: &str) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.entities.insert(name.to_string(), id);
        id
    }

    pub fn get(&self, name: &str) -> Option<&u32> {
        self.entities.get(name)
    }
}

/// AI goal registry.
pub struct AiGoalRegistry {
    goals: HashMap<String, String>,
}

impl AiGoalRegistry {
    pub fn new() -> Self {
        Self {
            goals: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: &str, goal_class: &str) {
        self.goals.insert(name.to_string(), goal_class.to_string());
    }
}

/// Mechanic registry.
pub struct MechanicRegistry {
    mechanics: HashMap<String, Mechanic>,
}

impl MechanicRegistry {
    pub fn new() -> Self {
        Self {
            mechanics: HashMap::new(),
        }
    }

    pub fn register(&mut self, id: &str, mechanic: Mechanic) {
        self.mechanics.insert(id.to_string(), mechanic);
    }
}

/// Error type for module operations.
#[derive(Debug)]
pub enum ModuleError {
    NotFound(String),
    MissingDependency(String),
    InitFailed(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::NotFound(s) => write!(f, "module not found: {s}"),
            ModuleError::MissingDependency(s) => write!(f, "missing dependency: {s}"),
            ModuleError::InitFailed(s) => write!(f, "initialization failed: {s}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Module loader: manages enabling/disabling modules per gamemode.
pub struct ModuleLoader {
    modules: HashMap<String, Box<dyn Module>>,
    enabled: HashMap<String, bool>, // module_id -> enabled
}

impl ModuleLoader {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            enabled: HashMap::new(),
        }
    }

    pub fn register(&mut self, module: Box<dyn Module>) {
        let id = module.id().to_string();
        self.enabled.insert(id.clone(), false);
        self.modules.insert(id, module);
    }

    pub fn enable(&mut self, id: &str, ctx: &ModuleCtx) -> Result<(), ModuleError> {
        let module = self.modules.get_mut(id).ok_or_else(|| ModuleError::NotFound(id.to_string()))?;
        for dep in module.dependencies() {
            if !self.enabled.get(dep).copied().unwrap_or(false) {
                return Err(ModuleError::MissingDependency(dep.to_string()));
            }
        }
        module.on_enable(ctx)?;
        self.enabled.insert(id.to_string(), true);
        Ok(())
    }

    pub fn disable(&mut self, id: &str) {
        if let Some(module) = self.modules.get_mut(id) {
            module.on_disable(&ModuleCtx::new());
        }
        self.enabled.insert(id.to_string(), false);
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.enabled.get(id).copied().unwrap_or(false)
    }

    pub fn get(&self, id: &str) -> Option<&dyn Module> {
        self.modules.get(id).map(|m| m.as_ref())
    }
}

impl Default for ModuleLoader {
    fn default() -> Self {
        Self::new()
    }
}

/// Command dispatcher (Brigadier-like, simplified).
pub struct CommandDispatcher {
    commands: HashMap<String, Box<dyn Command>>,
}

trait Command: Send + Sync {
    fn execute(&self, args: &[String]);
}

impl CommandDispatcher {
    pub fn new() -> Self {
        Self {
            commands: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: &str, command: Box<dyn Command>) {
        self.commands.insert(name.to_string(), command);
    }
}

impl Default for CommandDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

/// A mechanic registered in the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mechanic {
    pub id: String,
    pub name: String,
}
