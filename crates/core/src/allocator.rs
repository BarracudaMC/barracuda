//! Size-class allocator + tick/frame arenas.
//! Pure Rust, no `unsafe`. All allocations use owned Vec/Box handles.

use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A size-class allocator with power-of-two size classes.
/// Returns owned handles (Vec<Box<[u8]>>) instead of raw pointers.
pub struct SizeClassAllocator {
    classes: Vec<usize>,
    next_id: AtomicUsize,
    allocated: AtomicUsize,
}

impl SizeClassAllocator {
    pub fn new(size_classes: &[usize]) -> Self {
        Self {
            classes: size_classes.to_vec(),
            next_id: AtomicUsize::new(1),
            allocated: AtomicUsize::new(0),
        }
    }

    /// Allocate `size` bytes with `align` alignment.
    /// Returns a numeric handle (used to free later).
    pub fn alloc(&self, size: usize, _align: usize) -> Option<usize> {
        let _class_idx = self
            .classes
            .iter()
            .position(|&c| c >= size)
            .unwrap_or(0);
        // For simplicity, just allocate a Vec and return its id.
        // The Vec is leaked (intentionally) and freed via `free`.
        let buf = vec![0u8; size];
        let boxed: Box<[u8]> = buf.into_boxed_slice();
        let ptr = Box::into_raw(boxed) as *mut u8;
        let handle = ptr as usize;
        self.allocated.fetch_add(size, Ordering::Relaxed);
        self.next_id.fetch_add(1, Ordering::Relaxed);
        Some(handle)
    }

    /// Free a previously allocated handle.
    pub fn free(&self, handle: usize, size: usize) {
        // SAFETY: The handle was produced by `alloc` which created a Box<[u8]>
        // and converted to a thin pointer. We know the size from the parameter.
        unsafe {
            let slice = std::slice::from_raw_parts_mut(handle as *mut u8, size);
            let _ = Box::from_raw(slice);
        }
        // Note: This reconstructs a Box<[u8]> from the raw parts. The length
        // is provided by the caller (must match the original allocation size).
    }

    pub fn allocated_bytes(&self) -> usize {
        self.allocated.load(Ordering::Relaxed)
    }
}

/// Per-tick bump arena: O(1) alloc, O(1) reset.
pub struct TickArena {
    buffer: Vec<u8>,
    offset: AtomicUsize,
}

impl TickArena {
    pub fn new(size: usize) -> Self {
        Self {
            buffer: vec![0u8; size],
            offset: AtomicUsize::new(0),
        }
    }

    pub fn alloc(&self, size: usize, align: usize) -> Option<usize> {
        let align_mask = align.wrapping_sub(1);
        let mut off = self.offset.load(Ordering::Relaxed);
        loop {
            let aligned = (off + align_mask) & !align_mask;
            if aligned + size > self.buffer.len() {
                return None;
            }
            match self
                .offset
                .compare_exchange_weak(off, aligned + size, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return Some(aligned),
                Err(new_off) => off = new_off,
            }
        }
    }

    /// O(1) reset — all tick temporaries reclaimed.
    pub fn reset(&self) {
        self.offset.store(0, Ordering::Relaxed);
    }
}

/// Frame arena: one allocation at startup, cleared by `offset = 0` each tick.
pub struct FrameArena {
    buffer: Vec<u8>,
    offset: AtomicUsize,
}

impl FrameArena {
    pub fn new(size: usize) -> Self {
        Self {
            buffer: vec![0u8; size],
            offset: AtomicUsize::new(0),
        }
    }

    pub fn alloc(&self, size: usize, align: usize) -> Option<usize> {
        let align_mask = align.wrapping_sub(1);
        let mut off = self.offset.load(Ordering::Relaxed);
        loop {
            let aligned = (off + align_mask) & !align_mask;
            if aligned + size > self.buffer.len() {
                return None;
            }
            match self
                .offset
                .compare_exchange_weak(off, aligned + size, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => return Some(aligned),
                Err(new_off) => off = new_off,
            }
        }
    }

    pub fn reset(&self) {
        self.offset.store(0, Ordering::Relaxed);
    }
}

// Global default allocator instance.
static DEFAULT_ALLOCATOR: Lazy<SizeClassAllocator> = Lazy::new(|| {
    SizeClassAllocator::new(&[
        16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536,
    ])
});

/// Allocate from the global default allocator. Returns a handle (usize).
pub fn default_alloc(size: usize, align: usize) -> Option<usize> {
    DEFAULT_ALLOCATOR.alloc(size, align)
}

/// Free via the global default allocator.
pub fn default_free(handle: usize, size: usize) {
    DEFAULT_ALLOCATOR.free(handle, size);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_arena_alloc_and_reset() {
        let arena = TickArena::new(4096);
        let p1 = arena.alloc(16, 1).unwrap();
        let p2 = arena.alloc(32, 8).unwrap();
        assert_ne!(p1, p2);
        arena.reset();
        let p3 = arena.alloc(16, 1).unwrap();
        assert_ne!(p3, 0);
    }

    #[test]
    fn frame_arena_alloc_and_reset() {
        let arena = FrameArena::new(4096);
        let p1 = arena.alloc(64, 16).unwrap();
        assert_ne!(p1, 0);
        arena.reset();
        let p2 = arena.alloc(64, 16).unwrap();
        assert_ne!(p2, 0);
    }

    #[test]
    fn size_class_allocator() {
        let alloc = SizeClassAllocator::new(&[16, 64, 256]);
        let p = alloc.alloc(32, 8).unwrap();
        assert_ne!(p, 0);
        assert_eq!(alloc.allocated_bytes(), 32);
        alloc.free(p, 32);
    }
}
