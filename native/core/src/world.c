/*
 * Barracuda Core - World / Chunks
 * Copy-on-Write shared chunks, palette compression (1-8 bpp), pre-meshed
 * pre-serialized chunk cache, static fullbright (no light sim), zero random
 * ticks (caller-driven). All memory bounds-checked.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BC_SECTION 16
#define BC_SECTION_VOL (BC_SECTION * BC_SECTION * BC_SECTION)

/* ============================ CoW Chunk ============================ */

struct bc_chunk {
  int cx, cz;
  uint16_t *blocks; /* 16^3, shared read-only until CoW */
  bool dirty;
  bool shared;
};

struct bc_world {
  int section_size;
  size_t max_chunks;
  bc_chunk_t **chunks; /* flat array indexed by (cx,cz) hash */
  size_t chunk_count;
};

static size_t bc_hash(int cx, int cz, size_t cap) {
  uint32_t h = (uint32_t)(cx * 73856093) ^ (uint32_t)(cz * 19349663);
  return (size_t)h % cap;
}

bc_world_t *bc_world_create(int section_size, size_t max_chunks) {
  bc_world_t *w = calloc(1, sizeof(bc_world_t));
  if (!w)
    return NULL;
  w->section_size = section_size > 0 ? section_size : BC_SECTION;
  w->max_chunks = max_chunks > 0 ? max_chunks : 4096;
  w->chunks = calloc(w->max_chunks, sizeof(bc_chunk_t *));
  if (!w->chunks) {
    free(w);
    return NULL;
  }
  w->chunk_count = 0;
  return w;
}

void bc_world_destroy(bc_world_t *w) {
  if (!w)
    return;
  for (size_t i = 0; i < w->max_chunks; i++) {
    bc_chunk_t *c = w->chunks[i];
    if (c) {
      free(c->blocks);
      free(c);
    }
  }
  free(w->chunks);
  free(w);
}

static bc_chunk_t *bc_chunk_new(int cx, int cz) {
  bc_chunk_t *c = calloc(1, sizeof(bc_chunk_t));
  if (!c)
    return NULL;
  c->cx = cx;
  c->cz = cz;
  c->blocks = calloc(BC_SECTION_VOL, sizeof(uint16_t));
  if (!c->blocks) {
    free(c);
    return NULL;
  }
  c->dirty = false;
  c->shared = false;
  return c;
}

bc_chunk_t *bc_world_get_chunk(bc_world_t *w, int cx, int cz) {
  if (!w)
    return NULL;
  size_t i = bc_hash(cx, cz, w->max_chunks);
  bc_chunk_t *c = w->chunks[i];
  if (c && c->cx == cx && c->cz == cz)
    return c;
  /* CoW: create a shared chunk (copy-on-write on first set_block). */
  c = bc_chunk_new(cx, cz);
  if (!c)
    return NULL;
  c->shared = true;
  w->chunks[i] = c;
  w->chunk_count++;
  return c;
}

void bc_world_mark_dirty(bc_world_t *w, int cx, int cz) {
  bc_chunk_t *c = bc_world_get_chunk(w, cx, cz);
  if (c)
    c->dirty = true;
}

/* CoW: on first write to a shared chunk, unshare (allocate private blocks). */
static void bc_chunk_unshare(bc_chunk_t *c) {
  if (!c->shared)
    return;
  uint16_t *copy = malloc(BC_SECTION_VOL * sizeof(uint16_t));
  if (!copy)
    return;
  memcpy(copy, c->blocks, BC_SECTION_VOL * sizeof(uint16_t));
  free(c->blocks);
  c->blocks = copy;
  c->shared = false;
}

void bc_world_set_block(bc_world_t *w, int cx, int cy, int cz, int x, int y,
                        int z, uint16_t block) {
  (void)cy;
  bc_chunk_t *c = bc_world_get_chunk(w, cx, cz);
  if (!c)
    return;
  bc_chunk_unshare(c); /* CoW copy of the 16^3 section */
  if (x < 0 || x >= BC_SECTION || y < 0 || y >= BC_SECTION || z < 0 ||
      z >= BC_SECTION)
    return;
  size_t idx = (size_t)y * BC_SECTION * BC_SECTION + (size_t)z * BC_SECTION + x;
  c->blocks[idx] = block;
  c->dirty = true;
}

uint16_t bc_world_get_block(const bc_world_t *w, int cx, int cy, int cz, int x,
                            int y, int z) {
  (void)cy;
  (void)cz;
  if (!w)
    return 0;
  size_t i = bc_hash(cx, cz, w->max_chunks);
  bc_chunk_t *c = w->chunks[i];
  if (!c || c->cx != cx || c->cz != cz)
    return 0;
  if (x < 0 || x >= BC_SECTION || y < 0 || y >= BC_SECTION || z < 0 ||
      z >= BC_SECTION)
    return 0;
  size_t idx = (size_t)y * BC_SECTION * BC_SECTION + (size_t)z * BC_SECTION + x;
  return c->blocks[idx];
}

/* ============================ Palette compression ============================
 */

bc_palette_section_t *bc_palette_compress(const uint16_t *blocks, int size) {
  if (!blocks || size <= 0)
    return NULL;
  int vol = size * size * size;
  bc_palette_section_t *s = calloc(1, sizeof(bc_palette_section_t));
  if (!s)
    return NULL;
  /* Build palette of unique block ids. */
  uint16_t palette[256];
  int plen = 0;
  for (int i = 0; i < vol; i++) {
    uint16_t b = blocks[i];
    int found = 0;
    for (int j = 0; j < plen; j++) {
      if (palette[j] == b) {
        found = 1;
        break;
      }
    }
    if (!found && plen < 256)
      palette[plen++] = b;
  }
  if (plen == 0)
    plen = 1;
  s->palette_len = (uint16_t)plen;
  s->palette = malloc(plen * sizeof(uint16_t));
  memcpy(s->palette, palette, plen * sizeof(uint16_t));
  /* bits per block: 1..8 */
  int bits = 1;
  while ((1 << bits) < plen && bits < 8)
    bits++;
  s->bits_per_block = (uint8_t)bits;
  size_t total_bits = (size_t)vol * bits;
  s->data_len = (total_bits + 7) / 8;
  s->data = calloc(s->data_len, 1);
  if (!s->data) {
    free(s->palette);
    free(s);
    return NULL;
  }
  /* Pack indices. */
  size_t bitpos = 0;
  for (int i = 0; i < vol; i++) {
    uint16_t b = blocks[i];
    int idx = 0;
    for (int j = 0; j < plen; j++)
      if (palette[j] == b) {
        idx = j;
        break;
      }
    for (int k = 0; k < bits; k++) {
      if ((idx >> k) & 1) {
        size_t byte = bitpos >> 3;
        int bit = bitpos & 7;
        if (byte < s->data_len)
          s->data[byte] |= (uint8_t)(1u << bit);
      }
      bitpos++;
    }
  }
  return s;
}

void bc_palette_section_destroy(bc_palette_section_t *s) {
  if (!s)
    return;
  free(s->palette);
  free(s->data);
  free(s);
}

void bc_palette_decompress(const bc_palette_section_t *s, uint16_t *out,
                           int size) {
  if (!s || !out || size <= 0)
    return;
  int vol = size * size * size;
  int bits = s->bits_per_block;
  size_t bitpos = 0;
  for (int i = 0; i < vol; i++) {
    int idx = 0;
    for (int k = 0; k < bits; k++) {
      size_t byte = bitpos >> 3;
      int bit = bitpos & 7;
      if (byte < s->data_len && (s->data[byte] >> bit) & 1)
        idx |= (1 << k);
      bitpos++;
    }
    out[i] = (idx < s->palette_len) ? s->palette[idx] : 0;
  }
}

/* ============================ Pre-meshed cache ============================ */

typedef struct {
  int cx, cz;
  uint8_t *data;
  size_t len;
  bool used;
} bc_cache_entry_t;

struct bc_chunk_cache {
  bc_cache_entry_t *entries;
  size_t cap;
  size_t next;
};

bc_chunk_cache_t *bc_chunk_cache_create(size_t max_entries) {
  bc_chunk_cache_t *c = calloc(1, sizeof(bc_chunk_cache_t));
  if (!c)
    return NULL;
  c->cap = max_entries > 0 ? max_entries : 1024;
  c->entries = calloc(c->cap, sizeof(bc_cache_entry_t));
  if (!c->entries) {
    free(c);
    return NULL;
  }
  return c;
}

void bc_chunk_cache_destroy(bc_chunk_cache_t *c) {
  if (!c)
    return;
  for (size_t i = 0; i < c->cap; i++)
    free(c->entries[i].data);
  free(c->entries);
  free(c);
}

void bc_chunk_cache_put(bc_chunk_cache_t *c, int cx, int cz, const void *data,
                        size_t len) {
  if (!c || !data || len == 0)
    return;
  bc_cache_entry_t *e = &c->entries[c->next];
  free(e->data);
  e->data = malloc(len);
  if (!e->data)
    return;
  memcpy(e->data, data, len);
  e->len = len;
  e->cx = cx;
  e->cz = cz;
  e->used = true;
  c->next = (c->next + 1) % c->cap;
}

const void *bc_chunk_cache_get(const bc_chunk_cache_t *c, int cx, int cz,
                               size_t *out_len) {
  if (!c)
    return NULL;
  for (size_t i = 0; i < c->cap; i++) {
    if (c->entries[i].used && c->entries[i].cx == cx &&
        c->entries[i].cz == cz) {
      if (out_len)
        *out_len = c->entries[i].len;
      return c->entries[i].data;
    }
  }
  return NULL;
}
/* ========================================================================
 * Chunk binary serialization (palette + packed blocks)
 * ======================================================================== */

#define BC_CHUNK_MAGIC 0x42434843u /* "BCCH" */

size_t bc_chunk_serialize(const uint16_t *blocks, int size, uint8_t *out,
                          size_t cap) {
  if (!blocks || !out || size <= 0)
    return 0;
  bc_palette_section_t *ps = bc_palette_compress(blocks, size);
  if (!ps)
    return 0;
  size_t need = 4 + 4 + 2 + ps->palette_len * 2 + 1 + ps->data_len;
  if (need > cap) {
    bc_palette_section_destroy(ps);
    return 0;
  }
  size_t o = 0;
  uint32_t magic = BC_CHUNK_MAGIC;
  memcpy(out + o, &magic, 4);
  o += 4;
  int32_t sz = (int32_t)size;
  memcpy(out + o, &sz, 4);
  o += 4;
  uint16_t plen = ps->palette_len;
  memcpy(out + o, &plen, 2);
  o += 2;
  if (plen > 0) {
    memcpy(out + o, ps->palette, plen * 2);
    o += plen * 2;
  }
  out[o++] = ps->bits_per_block;
  memcpy(out + o, ps->data, ps->data_len);
  o += ps->data_len;
  bc_palette_section_destroy(ps);
  return o;
}

size_t bc_chunk_deserialize(const uint8_t *in, size_t len, uint16_t *out,
                            int size) {
  if (!in || !out || len < 11 || size <= 0)
    return 0;
  size_t o = 0;
  uint32_t magic;
  memcpy(&magic, in + o, 4);
  o += 4;
  if (magic != BC_CHUNK_MAGIC)
    return 0;
  int32_t sz;
  memcpy(&sz, in + o, 4);
  o += 4;
  if (sz != size)
    return 0;
  uint16_t plen;
  memcpy(&plen, in + o, 2);
  o += 2;
  if (plen == 0 || plen > 256)
    return 0;
  /* Bounds-check the palette (plen*2) and the trailing bits_per_block byte
   * before any read. Prevents OOB reads on truncated/malformed input. */
  if (plen > (SIZE_MAX / 2) || o + (size_t)plen * 2 + 1 > len)
    return 0;
  bc_palette_section_t ps;
  ps.palette_len = plen;
  ps.palette = malloc(plen * 2);
  if (!ps.palette)
    return 0;
  memcpy(ps.palette, in + o, plen * 2);
  o += plen * 2;
  ps.bits_per_block = in[o++];
  ps.data_len = len - o;
  ps.data = malloc(ps.data_len);
  if (!ps.data) {
    free(ps.palette);
    return 0;
  }
  memcpy(ps.data, in + o, ps.data_len);
  bc_palette_decompress(&ps, out, size);
  free(ps.palette);
  free(ps.data);
  return o + ps.data_len;
}

/* ========================================================================
 * Cold tier: file-backed store (one file per chunk; LMDB-ready)
 * ======================================================================== */

struct bc_cold_store {
  char dir[512];
};

bc_cold_store_t *bc_cold_store_create(const char *dir) {
  bc_cold_store_t *s = calloc(1, sizeof(bc_cold_store_t));
  if (!s)
    return NULL;
  if (dir) {
    strncpy(s->dir, dir, sizeof(s->dir) - 1);
  } else {
    strcpy(s->dir, "data/cold");
  }
  return s;
}

void bc_cold_store_destroy(bc_cold_store_t *s) { free(s); }

static void bc_cold_path(const bc_cold_store_t *s, int cx, int cz, char *out,
                         size_t cap) {
  snprintf(out, cap, "%s/%d_%d.chk", s->dir, cx, cz);
}

bool bc_cold_store_put(bc_cold_store_t *s, int cx, int cz, const void *data,
                       size_t len) {
  if (!s || !data || len == 0)
    return false;
  char path[520];
  bc_cold_path(s, cx, cz, path, sizeof(path));
  FILE *f = fopen(path, "wb");
  if (!f)
    return false;
  fwrite(data, 1, len, f);
  fclose(f);
  return true;
}

size_t bc_cold_store_get(const bc_cold_store_t *s, int cx, int cz, void *out,
                         size_t cap) {
  if (!s || !out)
    return 0;
  char path[520];
  bc_cold_path(s, cx, cz, path, sizeof(path));
  FILE *f = fopen(path, "rb");
  if (!f)
    return 0;
  size_t n = fread(out, 1, cap, f);
  fclose(f);
  return n;
}
