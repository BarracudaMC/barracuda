#include "barracuda/core.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
  /* Allocator test */
  bc_allocator_t *alloc = bc_alloc_create(1024 * 1024, NULL, 0);
  assert(alloc != NULL);

  void *a = bc_alloc(alloc, 100, 8);
  void *b = bc_alloc_zeroed(alloc, 64, 8);
  assert(a != NULL);
  assert(b != NULL);

  bc_free(alloc, a, 100);
  bc_free(alloc, b, 64);
  bc_tick_arena_t *arena = bc_tick_arena_create(alloc, 4096);
  assert(arena != NULL);
  void *ta = bc_tick_alloc(arena, 256, 8);
  assert(ta != NULL);
  (void)ta;
  bc_tick_reset(arena);
  void *ta2 = bc_tick_alloc(arena, 256, 8);
  assert(ta2 != NULL);
  (void)ta2;
  bc_tick_arena_destroy(arena);

  bc_alloc_destroy(alloc);
  printf("allocator_test: PASS\n");
  return 0;
}