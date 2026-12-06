/*
 * Barracuda Core - Allocator
 * Bare-metal memory management:
 *   - Size-class free lists (fast path, no fragmentation)
 * - Per-tick bump arenas (O(1) alloc, O(1) reset)
 * - Compressed 32-bit references into 64-bit heaps (<4GB)
 * - No system malloc in hot path
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>

/* ========================================================================
 * Size-class allocator
 * ======================================================================== */

typedef struct {
  size_t size;
  size_t align;
  _Atomic void *free_list;
} bc_size_class_t;

struct bc_allocator {
  bc_size_class_t *classes;
  size_t num_classes;
  size_t arena_size;
  void *arena_base;
  _Atomic size_t arena_used;
};

static const size_t default_classes[] = {16,   32,   64,   128,  256,  512,
                                         1024, 2048, 4096, 8192, 16384};

static inline size_t bc_align_up(size_t v, size_t a) {
  return (v + a - 1) & ~(a - 1);
}

bc_allocator_t *bc_alloc_create(size_t arena_size, const size_t *size_classes,
                                size_t num_classes) {
  bc_allocator_t *alloc = calloc(1, sizeof(bc_allocator_t));
  if (!alloc)
    return NULL;

  alloc->arena_size = arena_size ? arena_size : (64u * 1024u * 1024u);

  if (size_classes && num_classes > 0) {
    alloc->classes = calloc(num_classes, sizeof(bc_size_class_t));
    if (!alloc->classes) {
      free(alloc);
      return NULL;
    }
    for (size_t i = 0; i < num_classes; i++) {
      alloc->classes[i].size = size_classes[i];
      alloc->classes[i].align = 8;
      atomic_store(&alloc->classes[i].free_list, NULL);
    }
    alloc->num_classes = num_classes;
  } else {
    size_t n = sizeof(default_classes) / sizeof(default_classes[0]);
    alloc->classes = calloc(n, sizeof(bc_size_class_t));
    if (!alloc->classes) {
      free(alloc);
      return NULL;
    }
    for (size_t i = 0; i < n; i++) {
      alloc->classes[i].size = default_classes[i];
      alloc->classes[i].align = 8;
      atomic_store(&alloc->classes[i].free_list, NULL);
    }
    alloc->num_classes = n;
  }

  alloc->arena_base = NULL;
  atomic_store(&alloc->arena_used, 0);
  return alloc;
}

void bc_alloc_destroy(bc_allocator_t *alloc) {
  if (!alloc)
    return;
  free(alloc->classes);
  free(alloc->arena_base);
  free(alloc);
}

void *bc_alloc(bc_allocator_t *alloc, size_t size, size_t align) {
  if (!alloc || size == 0)
    return NULL;
  if (align == 0)
    align = 8;
  align = bc_align_up(align, 8);

  /* Try size-class free list (lock-free) */
  for (size_t i = 0; i < alloc->num_classes; i++) {
    if (size <= alloc->classes[i].size && align <= alloc->classes[i].align) {
      void *node = atomic_load(&alloc->classes[i].free_list);
      if (node) {
        void *next = *(void **)node;
        if (atomic_compare_exchange_weak(&alloc->classes[i].free_list, &node,
                                         next)) {
          return node;
        }
        /* retry handled by loop re-read */
        i = (size_t)-1;
        continue;
      }
      break;
    }
  }

  /* Bump-allocate from arena */
  if (!alloc->arena_base) {
    alloc->arena_base = malloc(alloc->arena_size);
    if (!alloc->arena_base)
      return NULL;
  }

  size_t used = atomic_load(&alloc->arena_used);
  size_t aligned = bc_align_up(used, align);
  if (aligned + size > alloc->arena_size) {
    /* Arena exhausted - fall back to system malloc (rare) */
    void *p = malloc(size);
    return p;
  }

  if (atomic_compare_exchange_weak(&alloc->arena_used, &used, aligned + size)) {
    return (uint8_t *)alloc->arena_base + aligned;
  }
  /* Race - retry */
  return bc_alloc(alloc, size, align);
}

void *bc_alloc_zeroed(bc_allocator_t *alloc, size_t size, size_t align) {
  void *p = bc_alloc(alloc, size, align);
  if (p)
    memset(p, 0, size);
  return p;
}

void bc_free(bc_allocator_t *alloc, void *ptr, size_t size) {
  if (!alloc || !ptr)
    return;

  /* Arena pointers are reclaimed wholesale (arena reset); never free() them.
   * Only size-class blocks that live inside the arena go on a free list. */
  if (alloc->arena_base &&
      (uint8_t *)ptr >= (uint8_t *)alloc->arena_base &&
      (uint8_t *)ptr < (uint8_t *)alloc->arena_base + alloc->arena_size) {
    for (size_t i = 0; i < alloc->num_classes; i++) {
      if (size <= alloc->classes[i].size) {
        void *head = atomic_load(&alloc->classes[i].free_list);
        *(void **)ptr = head;
        while (!atomic_compare_exchange_weak(&alloc->classes[i].free_list, &head,
                                             ptr)) {
          *(void **)ptr = head;
        }
        return;
      }
    }
    /* Arena pointer with no matching size class: leave for wholesale reclaim. */
    return;
  }
  /* Non-arena pointer (malloc fallback): free directly. */
  free(ptr);
}

/* ========================================================================
 * Compressed 32-bit references
 * ======================================================================== */

bc_ref_t bc_ref_alloc(bc_allocator_t *alloc, void *ptr) {
  (void)alloc;
  uintptr_t addr = (uintptr_t)ptr;
  if (addr > 0xFFFFFFFFu)
    return BC_REF_NULL; /* >4GB not supported */
  return (bc_ref_t)addr;
}

void *bc_ref_resolve(bc_allocator_t *alloc, bc_ref_t ref) {
  (void)alloc;
  if (ref == BC_REF_NULL)
    return NULL;
  return (void *)(uintptr_t)ref;
}

/* ========================================================================
 * Per-tick bump arena
 * ======================================================================== */

struct bc_tick_arena {
  bc_allocator_t *parent;
  uint8_t *base;
  size_t size;
  _Atomic size_t used;
};

bc_tick_arena_t *bc_tick_arena_create(bc_allocator_t *parent, size_t size) {
  (void)parent;
  bc_tick_arena_t *arena = calloc(1, sizeof(bc_tick_arena_t));
  if (!arena)
    return NULL;
  arena->size = size;
  arena->base = malloc(size);
  if (!arena->base) {
    free(arena);
    return NULL;
  }
  atomic_store(&arena->used, 0);
  return arena;
}

void bc_tick_arena_destroy(bc_tick_arena_t *arena) {
  if (!arena)
    return;
  free(arena->base);
  free(arena);
}

void *bc_tick_alloc(bc_tick_arena_t *arena, size_t size, size_t align) {
  if (align == 0)
    align = 8;
  size_t used = atomic_load(&arena->used);
  size_t aligned = bc_align_up(used, align);
  if (aligned + size > arena->size)
    return NULL;
  if (atomic_compare_exchange_weak(&arena->used, &used, aligned + size)) {
    return arena->base + aligned;
  }
  return bc_tick_alloc(arena, size, align);
}

void *bc_tick_alloc_zeroed(bc_tick_arena_t *arena, size_t size, size_t align) {
  void *p = bc_tick_alloc(arena, size, align);
  if (p)
    memset(p, 0, size);
  return p;
}

void bc_tick_reset(bc_tick_arena_t *arena) {
  if (arena)
    atomic_store(&arena->used, 0);
}