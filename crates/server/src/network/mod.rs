//! network/mod.rs
//! Module entry point for network sync.

pub mod sync;

pub use sync::SyncRegistry;

/// Network handle for the server (simple TCP listener wrapper).
pub struct NetworkHandle {
    bind: String,
}

impl NetworkHandle {
    pub fn new(bind: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self { bind: bind.to_string() })
    }

    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        tracing::info!("Network listening on {}", self.bind);
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    pub fn sync(&mut self, delta_ms: u32) {
        // Sync entity positions, chunk data, etc. to connected players
        // Implementation depends on the network layer
    }
}
