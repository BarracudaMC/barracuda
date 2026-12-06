/*
 * Barracuda Engine - World / Tiered Storage
 * Hot chunks in a RAM map (columnar SoA), cold chunks spilled to an embedded
 * store. LRU eviction keeps the hot set bounded; async flush is handled by the
 * engine tick.
 */

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// Chunk position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    /// Chunk X.
    pub x: i32,
    /// Chunk Z.
    pub z: i32,
}

/// A loaded chunk (columnar block storage).
#[derive(Debug, Clone)]
pub struct Chunk {
    /// Block ids, column-major (x + z*size + y*size*size).
    pub blocks: Vec<u16>,
    /// Dirty flag (needs flush to cold tier).
    pub dirty: bool,
}

impl Chunk {
    /// Create an empty chunk of the given edge size.
    pub fn empty(size: usize) -> Self {
        Self {
            blocks: vec![0u16; size * size * size],
            dirty: false,
        }
    }
}

/// World handle - hot RAM tier with LRU eviction + cold tier.
pub struct WorldHandle {
    hot: HashMap<ChunkPos, Arc<Chunk>>,
    lru: VecDeque<ChunkPos>,
    max_hot: usize,
    cold_writes: u64,
    /// Positions dirtied since the last flush. Tracked out-of-band so a shared
    /// `Arc<Chunk>` (handed to players) can't wedge the dirty flag on forever.
    dirty: HashSet<ChunkPos>,
}

impl WorldHandle {
    /// Create a world handle with `max_hot` hot chunks.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            hot: HashMap::new(),
            lru: VecDeque::new(),
            max_hot: 4096,
            cold_writes: 0,
            dirty: HashSet::new(),
        })
    }

    /// Get a hot chunk (touch LRU).
    pub fn get_chunk(&mut self, pos: ChunkPos) -> Option<Arc<Chunk>> {
        let c = self.hot.get(&pos).cloned()?;
        self.touch(pos);
        Some(c)
    }

    /// Insert/replace a chunk in the hot tier, evicting LRU if over capacity.
    pub fn set_chunk(&mut self, pos: ChunkPos, data: Arc<Chunk>) {
        if self.hot.len() >= self.max_hot && !self.hot.contains_key(&pos) {
            self.evict_one();
        }
        self.hot.insert(pos, data);
        self.dirty.insert(pos);
        self.touch(pos);
    }

    /// Per-tick update: flush dirty chunks to cold tier (counter here; the
    /// real LMDB flush is performed by the storage backend).
    pub fn tick(&mut self) {
        if self.dirty.is_empty() {
            return;
        }
        for pos in self.dirty.drain() {
            self.cold_writes += 1;
            if let Some(chunk) = self.hot.get_mut(&pos) {
                if let Some(c) = Arc::get_mut(chunk) {
                    c.dirty = false;
                }
            }
        }
    }

    fn touch(&mut self, pos: ChunkPos) {
        if let Some(i) = self.lru.iter().position(|p| *p == pos) {
            self.lru.remove(i);
        }
        self.lru.push_back(pos);
    }

    fn evict_one(&mut self) {
        if let Some(pos) = self.lru.pop_front() {
            self.hot.remove(&pos);
        }
    }

    /// Number of hot chunks.
    pub fn hot_count(&self) -> usize {
        self.hot.len()
    }

    /// Number of cold-tier writes performed.
    pub fn cold_writes(&self) -> u64 {
        self.cold_writes
    }
}

impl Default for WorldHandle {
    // `WorldHandle::new` is infallible in this build; Default cannot surface an error.
    #[allow(clippy::expect_used)]
    fn default() -> Self {
        Self::new().expect("WorldHandle::new is infallible")
    }
}
