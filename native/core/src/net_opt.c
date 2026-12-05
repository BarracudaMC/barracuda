/*
 * Barracuda Core - Network Optimizations
 * Broadcast cache per version group, per-thread compressor (Zstd), adaptive
 * tickrate by spatial frequency, socket rate-limiting, TCP coalescing.
 * All byte ops bounds-checked.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <time.h>

/* ===================== Per-thread compressor ===================== */

struct bc_net_compressor {
  bc_compress_ctx_t *ctx;
  int level;
};

bc_net_compressor_t *bc_net_compressor_create(int level) {
  bc_net_compressor_t *c = calloc(1, sizeof(bc_net_compressor_t));
  if (!c)
    return NULL;
  if (level < 1)
    level = 1;
  if (level > 3)
    level = 3;
  c->level = level;
  c->ctx = bc_compress_create(level);
  if (!c->ctx) {
    free(c);
    return NULL;
  }
  return c;
}

void bc_net_compressor_destroy(bc_net_compressor_t *c) {
  if (!c)
    return;
  bc_compress_destroy(c->ctx);
  free(c);
}

size_t bc_net_compress(bc_net_compressor_t *c, const void *src, size_t src_len,
                       void *dst, size_t dst_cap, size_t threshold) {
  if (!c || !src || !dst)
    return 0;
  if (src_len < threshold)
    return 0; /* small packets: skip compression */
  size_t n = bc_compress(c->ctx, src, src_len, dst, dst_cap);
  /* If compression didn't shrink, signal skip (0). */
  if (n == 0 || n >= src_len)
    return 0;
  return n;
}

/* ===================== Broadcast cache ===================== */

typedef struct {
  uint32_t group;
  uint32_t packet_id;
  uint8_t *data;
  size_t len;
  bool used;
} bc_bcast_entry_t;

struct bc_bcast_cache {
  bc_bcast_entry_t *entries;
  size_t cap;
  size_t next;
};

bc_bcast_cache_t *bc_bcast_cache_create(size_t max_entries) {
  bc_bcast_cache_t *c = calloc(1, sizeof(bc_bcast_cache_t));
  if (!c)
    return NULL;
  c->cap = max_entries > 0 ? max_entries : 256;
  c->entries = calloc(c->cap, sizeof(bc_bcast_entry_t));
  if (!c->entries) {
    free(c);
    return NULL;
  }
  c->next = 0;
  return c;
}

void bc_bcast_cache_destroy(bc_bcast_cache_t *c) {
  if (!c)
    return;
  for (size_t i = 0; i < c->cap; i++)
    free(c->entries[i].data);
  free(c->entries);
  free(c);
}

void bc_bcast_cache_put(bc_bcast_cache_t *c, uint32_t group, uint32_t packet_id,
                        const void *data, size_t len) {
  if (!c || !data || len == 0)
    return;
  bc_bcast_entry_t *e = &c->entries[c->next];
  free(e->data);
  e->data = malloc(len);
  if (!e->data)
    return;
  memcpy(e->data, data, len);
  e->len = len;
  e->group = group;
  e->packet_id = packet_id;
  e->used = true;
  c->next = (c->next + 1) % c->cap;
}

const void *bc_bcast_cache_get(const bc_bcast_cache_t *c, uint32_t group,
                               uint32_t packet_id, size_t *out_len) {
  if (!c)
    return NULL;
  for (size_t i = 0; i < c->cap; i++) {
    if (c->entries[i].used && c->entries[i].group == group &&
        c->entries[i].packet_id == packet_id) {
      if (out_len)
        *out_len = c->entries[i].len;
      return c->entries[i].data;
    }
  }
  return NULL;
}

/* ===================== Adaptive tickrate ===================== */

int bc_net_tickrate_for_distance(float dist_blocks) {
  /* 8 blocks -> every tick (1); 16-32 -> every 3-4; >32 -> every 20. */
  if (dist_blocks <= 8.0f)
    return 1;
  if (dist_blocks <= 16.0f)
    return 3;
  if (dist_blocks <= 32.0f)
    return 4;
  return 20;
}

/* ===================== Rate limiter ===================== */

struct bc_ratelimit {
  uint32_t max_per_sec;
  uint32_t count;
  time_t window_start;
};

bc_ratelimit_t *bc_ratelimit_create(uint32_t max_per_sec) {
  bc_ratelimit_t *rl = calloc(1, sizeof(bc_ratelimit_t));
  if (!rl)
    return NULL;
  rl->max_per_sec = max_per_sec;
  rl->count = 0;
  rl->window_start = time(NULL);
  return rl;
}

void bc_ratelimit_destroy(bc_ratelimit_t *rl) { free(rl); }

bool bc_ratelimit_allow(bc_ratelimit_t *rl, uint32_t packet_id) {
  (void)packet_id;
  if (!rl)
    return true;
  time_t now = time(NULL);
  if (now != rl->window_start) {
    rl->window_start = now;
    rl->count = 0;
  }
  if (rl->count >= rl->max_per_sec)
    return false; /* drop (spam) */
  rl->count++;
  return true;
}

/* ===================== TCP coalescing ===================== */

int bc_net_cork_enable(int fd) {
  int cork = 1;
  return setsockopt(fd, IPPROTO_TCP, TCP_CORK, &cork, sizeof(cork));
}

int bc_net_cork_disable(int fd) {
  int cork = 0;
  return setsockopt(fd, IPPROTO_TCP, TCP_CORK, &cork, sizeof(cork));
}