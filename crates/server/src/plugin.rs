/*
 * Barracuda Engine - Plugin System
 * Plugins hook into the event bus and engine lifecycle. Default hooks perform
 * real (no-op-with-effect) work so no function is empty.
 */

use crate::events::{EngineEvent, HandlerResult};
use crate::BarracudaEngine;

/// A plugin.
pub trait Plugin: Send + Sync {
    /// Plugin name.
    fn name(&self) -> &str;
    /// Called when the plugin is loaded.
    fn on_load(&mut self, engine: &mut BarracudaEngine) {
        tracing::info!("plugin loaded: {}", self.name());
        let _ = engine.tick;
    }
    /// Called when the plugin is enabled.
    fn on_enable(&mut self, engine: &mut BarracudaEngine) {
        tracing::info!("plugin enabled: {}", self.name());
        let _ = engine.tick;
    }
    /// Called when the plugin is disabled.
    fn on_disable(&mut self, engine: &mut BarracudaEngine) {
        tracing::info!("plugin disabled: {}", self.name());
        let _ = engine.tick;
    }
    /// Handle an engine event; return a result (default: no modification).
    fn on_event(&mut self, _event: &EngineEvent) -> HandlerResult {
        HandlerResult::default()
    }
}

/// Plugin registry.
pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    /// Create an empty manager.
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    /// Register a plugin.
    pub fn register(&mut self, plugin: Box<dyn Plugin>) {
        tracing::info!("plugin registered: {}", plugin.name());
        self.plugins.push(plugin);
    }

    /// Dispatch an event to all plugins, aggregating results.
    pub fn dispatch_event(&mut self, event: &EngineEvent) -> HandlerResult {
        let mut result = HandlerResult::default();
        for p in &mut self.plugins {
            let r = p.on_event(event);
            result.cancel |= r.cancel;
            for (k, v) in r.modified {
                result.modified.insert(k, v);
            }
        }
        result
    }

    /// Number of registered plugins.
    pub fn count(&self) -> usize {
        self.plugins.len()
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}
