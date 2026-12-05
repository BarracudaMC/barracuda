#ifndef BARRACUDA_ALLOC_H
#define BARRACUDA_ALLOC_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Barracuda Allocator
 * Bare-metal memory management: size-class free lists, per-tick bump arenas,
 * and compressed 32-bit handles. No system malloc in the hot path.
 */

typedef struct bc_allocator bc_allocator_t;
typedef struct bc_tick_arena bc_tick_arena_t;

/* Create an allocator with an optional set of size classes (bytes).
 * Pass NULL/0 for the default classes (16 B .. 4 KiB, power of two). */
bc_allocator_t *bc_alloc_create(size_t arena_size, const size_t *size_classes,
                                size_t num_classes);
void bc_alloc_destroy(bc_allocator_t *alloc);

/* Allocate / free. `size` is required on free to pick the size class. */
void *bc_alloc(bc_allocator_t *alloc, size_t size, size_t align);
void *bc_alloc_zeroed(bc_allocator_t *alloc, size_t size, size_t align);
void bc_free(bc_allocator_t *alloc, void *ptr, size_t size);

/* Per-tick bump arena: O(1) alloc, O(1) reset (no per-object free). */
bc_tick_arena_t *bc_tick_arena_create(bc_allocator_t *parent, size_t size);
void bc_tick_arena_destroy(bc_tick_arena_t *arena);
void *bc_tick_alloc(bc_tick_arena_t *arena, size_t size, size_t align);
void *bc_tick_alloc_zeroed(bc_tick_arena_t *arena, size_t size, size_t align);
void bc_tick_reset(bc_tick_arena_t *arena);

#ifdef __cplusplus
}
#endif

#endif /* BARRACUDA_ALLOC_H */