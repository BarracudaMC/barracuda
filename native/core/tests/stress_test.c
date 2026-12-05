#include "barracuda/core.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
  bc_allocator_t *alloc = bc_alloc_create(4 * 1024 * 1024, NULL, 0);
  assert(alloc);

  /* Allocator churn: alloc/free across size classes */
  for (int i = 0; i < 10000; i++) {
    size_t sz = (size_t)(i % 2048) + 1;
    void *p = bc_alloc(alloc, sz, 8);
    assert(p);
    bc_free(alloc, p, sz);
  }

  /* Tick arena churn */
  bc_tick_arena_t *ta = bc_tick_arena_create(alloc, 65536);
  for (int i = 0; i < 1000; i++) {
    void *p = bc_tick_alloc(ta, 128, 8);
    (void)p;
    assert(p);
    if (i % 100 == 0)
      bc_tick_reset(ta);
  }
  bc_tick_arena_destroy(ta);

  /* Codec: many packets with rewind */
  uint8_t buf[4096];
  for (int i = 0; i < 5000; i++) {
    bc_packet_t *p = bc_packet_create(buf, sizeof(buf), alloc);
    bc_write_varint(p, (uint32_t)i);
    bc_write_string(p, "test_string_payload");
    char out[64];
    bc_packet_rewind(p);
    uint32_t v = bc_read_varint(p);
    (void)v;
    assert(v == (uint32_t)i);
    size_t n = bc_read_string_copy(p, out, sizeof(out));
    (void)n;
    assert(n == 19 && strcmp(out, "test_string_payload") == 0);
    bc_packet_destroy(p);
  }

  /* Mesh: 16x16x16 random blocks */
  uint8_t blocks[16 * 16 * 16];
  for (int i = 0; i < 16 * 16 * 16; i++)
    blocks[i] = (uint8_t)(i % 3 == 0);
  bc_chunk_mesh_t *m = bc_mesh_generate(blocks, 16, 16, 16, alloc);
  assert(m != NULL);
  bc_mesh_destroy(m);

  /* Interpolation ring */
  bc_entity_interp_t *it = bc_interp_create(32);
  for (int i = 0; i < 100; i++) {
    bc_vec3_t pos = {(float)i, 64.0f, 0.0f};
    bc_vec3_t vel = {1.0f, 0.0f, 0.0f};
    bc_interp_push(it, (uint64_t)i, &pos, &vel);
  }
  bc_vec3_t g = bc_interp_get(it, 50);
  (void)g;
  assert(g.x > 0.0f);
  bc_interp_destroy(it);

  /* Batch */
  bc_batch_t *b = bc_batch_create(64, 8192);
  for (int i = 0; i < 10; i++)
    bc_batch_add(b, "data", 4);
  uint8_t obuf[8192];
  size_t w = bc_batch_flush(b, 0, obuf, sizeof(obuf));
  (void)w;
  assert(w > 0);
  bc_batch_destroy(b);

  bc_alloc_destroy(alloc);
  printf("stress_test: PASS\n");
  return 0;
}