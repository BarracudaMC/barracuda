#include "barracuda/core.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
  /* Frame arena: alloc + reset */
  bc_frame_arena_t *fa = bc_frame_arena_create(1 << 20);
  assert(fa);
  for (int i = 0; i < 1000; i++) {
    void *p = bc_frame_alloc(fa, 64, 16);
    assert(p);
    if (i % 50 == 0)
      bc_frame_reset(fa);
  }
  bc_frame_arena_destroy(fa);

  /* SoA player: add + distance + SIMD8 */
  bc_player_soa_t *soa = bc_player_soa_create(64);
  assert(soa);
  for (int i = 0; i < 32; i++) {
    bc_player_soa_add(soa, (float)i, 64.0f, 0.0f, 0, 0, 100, 0, 0, 0x1);
  }
  float d8[8];
  bc_player_soa_dist8_sq(soa, 0, 5.0f, 64.0f, 0.0f, d8);
  for (int i = 0; i < 8; i++)
    assert(d8[i] >= 0.0f);
  float d = bc_player_soa_dist_sq(soa, 3, 3.0f, 64.0f, 0.0f);
  assert(d < 1.0f);
  bc_player_soa_destroy(soa);

  /* net_opt: compressor + broadcast cache + ratelimit + tickrate */
  bc_net_compressor_t *comp = bc_net_compressor_create(1);
  assert(comp);
  uint8_t src[4096], dst[8192];
  for (int i = 0; i < 4096; i++)
    src[i] = (uint8_t)(i & 0x7);
  size_t csize = bc_net_compress(comp, src, sizeof(src), dst, sizeof(dst), 512);
  assert(csize <= sizeof(dst));
  bc_net_compressor_destroy(comp);

  bc_bcast_cache_t *bc = bc_bcast_cache_create(16);
  assert(bc);
  bc_bcast_cache_put(bc, 1, 2, src, 128);
  size_t glen = 0;
  const void *g = bc_bcast_cache_get(bc, 1, 2, &glen);
  assert(g && glen == 128);
  bc_bcast_cache_destroy(bc);

  bc_ratelimit_t *rl = bc_ratelimit_create(1000);
  assert(rl);
  for (int i = 0; i < 100; i++)
    assert(bc_ratelimit_allow(rl, 0));
  bc_ratelimit_destroy(rl);
  assert(bc_net_tickrate_for_distance(4.0f) == 1);
  assert(bc_net_tickrate_for_distance(40.0f) == 20);

  /* world: CoW chunks + palette + cache */
  bc_world_t *w = bc_world_create(16, 128);
  assert(w);
  bc_world_set_block(w, 0, 0, 0, 1, 2, 3, 5);
  uint16_t blk = bc_world_get_block(w, 0, 0, 0, 1, 2, 3);
  assert(blk == 5);
  bc_world_mark_dirty(w, 0, 0);
  bc_world_destroy(w);

  uint16_t blocks[4096];
  for (int i = 0; i < 4096; i++)
    blocks[i] = (uint16_t)(i % 4);
  bc_palette_section_t *ps = bc_palette_compress(blocks, 16);
  assert(ps && ps->bits_per_block == 2);
  uint16_t out[4096];
  bc_palette_decompress(ps, out, 16);
  assert(memcmp(out, blocks, sizeof(blocks)) == 0);
  bc_palette_section_destroy(ps);

  bc_chunk_cache_t *cc = bc_chunk_cache_create(8);
  assert(cc);
  bc_chunk_cache_put(cc, 1, 1, src, 64);
  size_t clen = 0;
  const void *cg = bc_chunk_cache_get(cc, 1, 1, &clen);
  assert(cg && clen == 64);
  bc_chunk_cache_destroy(cc);

  /* spatial grid + fast AABB */
  bc_spatial_t *sp = bc_spatial_create(16.0f, 64);
  assert(sp);
  for (int i = 0; i < 100; i++)
    bc_spatial_insert(sp, (uint32_t)i, (float)i, 0, 0);
  uint32_t q[64];
  int qn = bc_spatial_query(sp, 0, 0, 0, 32.0f, q, 64);
  assert(qn > 0);
  bc_spatial_destroy(sp);
  assert(!bc_fast_aabb_collides(0.5f, 0.5f, 0.5f, blocks, 16));

  /* vanilla registry lookups */
  assert(bc_block_is_solid(1));       /* stone */
  assert(!bc_block_is_solid(8));      /* water is not solid */
  assert(bc_block_is_liquid(8));      /* water flag */
  assert(bc_block_is_ice(79));        /* ice flag */
  assert(bc_block_is_stairs(163));    /* stairs flag */
  assert(bc_block_is_ladder(65));     /* ladder flag */
  assert(bc_block_def(1) != NULL);    /* stone def exists */
  assert(bc_block_def(9999) == NULL); /* unknown id safe */

  /* chunk serialization roundtrip */
  uint8_t ser[8192];
  size_t slen = bc_chunk_serialize(blocks, 16, ser, sizeof(ser));
  assert(slen > 0);
  uint16_t deser[4096];
  size_t dlen = bc_chunk_deserialize(ser, slen, deser, 16);
  assert(dlen == slen);
  assert(memcmp(deser, blocks, sizeof(blocks)) == 0);

  /* cold store put/get */
  bc_cold_store_t *cs = bc_cold_store_create("/tmp/bc_cold_test");
  assert(cs);
  assert(bc_cold_store_put(cs, 1, 1, ser, slen));
  uint8_t cbuf[8192];
  size_t clen2 = bc_cold_store_get(cs, 1, 1, cbuf, sizeof(cbuf));
  assert(clen2 == slen);
  bc_cold_store_destroy(cs);

  printf("opt_stress_test: PASS\n");
  return 0;
}