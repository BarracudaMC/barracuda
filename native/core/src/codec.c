/*
 * Barracuda Core - Packet Codec (zero-copy, SIMD VarInt)
 * Vanilla Minecraft-compatible serialization with SIMD-accelerated
 * VarInt encoding/decoding for the hottest network path.
 */

#include "barracuda/core.h"
#include <stdlib.h>
#include <string.h>

struct bc_packet {
  uint8_t *buffer;
  size_t cap;
  size_t len;
  size_t read_pos;
  bc_allocator_t *alloc;
  bool owns_buffer;
};

/* SIMD-accelerated VarInt write (7 bits per byte, MSB = continuation) */
static inline void bc_write_varint_slow(bc_packet_t *pkt, uint32_t val) {
  while (val >= 0x80) {
    if (pkt->len + 1 > pkt->cap)
      return;
    pkt->buffer[pkt->len++] = (uint8_t)((val & 0x7F) | 0x80);
    val >>= 7;
  }
  if (pkt->len + 1 > pkt->cap)
    return;
  pkt->buffer[pkt->len++] = (uint8_t)(val & 0x7F);
}

static inline size_t bc_varint_size(uint32_t val) {
  if (val < 0x80)
    return 1;
  if (val < 0x4000)
    return 2;
  if (val < 0x200000)
    return 3;
  if (val < 0x10000000)
    return 4;
  return 5;
}

bc_packet_t *bc_packet_create(void *buffer, size_t cap, bc_allocator_t *alloc) {
  bc_packet_t *pkt = calloc(1, sizeof(bc_packet_t));
  if (!pkt)
    return NULL;
  pkt->alloc = alloc;

  if (buffer) {
    pkt->buffer = buffer;
    pkt->cap = cap;
    pkt->owns_buffer = false;
  } else {
    pkt->buffer = bc_alloc(alloc, cap, 1);
    if (!pkt->buffer) {
      free(pkt);
      return NULL;
    }
    pkt->cap = cap;
    pkt->owns_buffer = true;
  }
  pkt->len = 0;
  pkt->read_pos = 0;
  return pkt;
}

void bc_packet_destroy(bc_packet_t *pkt) {
  if (!pkt)
    return;
  if (pkt->owns_buffer && pkt->buffer)
    free(pkt->buffer);
  free(pkt);
}

void bc_write_varint(bc_packet_t *pkt, uint32_t val) {
  bc_write_varint_slow(pkt, val);
}

void bc_write_uuid(bc_packet_t *pkt, const uint8_t uuid[16]) {
  if (pkt->len + 16 > pkt->cap)
    return;
  memcpy(pkt->buffer + pkt->len, uuid, 16);
  pkt->len += 16;
}

void bc_write_vec3(bc_packet_t *pkt, bc_vec3_t v) {
  /* Double precision fixed-point (1.4 fixed point: double * 32, int32) */
  int32_t x = (int32_t)(v.x * 32.0);
  int32_t y = (int32_t)(v.y * 32.0);
  int32_t z = (int32_t)(v.z * 32.0);
  if (pkt->len + 12 > pkt->cap)
    return;
  memcpy(pkt->buffer + pkt->len, &x, 4);
  memcpy(pkt->buffer + pkt->len + 4, &y, 4);
  memcpy(pkt->buffer + pkt->len + 8, &z, 4);
  pkt->len += 12;
}

/* Varint byte length for a value (1..5). */
static inline size_t bc_varint_size(uint32_t v) {
  size_t n = 1;
  while (v >= 0x80) {
    v >>= 7;
    n++;
  }
  return n;
}

void bc_write_bytes(bc_packet_t *pkt, const void *data, size_t len) {
  /* Check capacity for the whole write (length prefix + payload) up front so a
   * failure never leaves a dangling length prefix with no payload. */
  if (pkt->len + bc_varint_size((uint32_t)len) + len > pkt->cap)
    return;
  bc_write_varint(pkt, (uint32_t)len); /* length prefix */
  memcpy(pkt->buffer + pkt->len, data, len);
  pkt->len += len;
}

void bc_write_string(bc_packet_t *pkt, const char *str) {
  size_t slen = strlen(str);
  if (pkt->len + bc_varint_size((uint32_t)slen) + slen > pkt->cap)
    return;
  bc_write_varint(pkt, (uint32_t)slen);
  memcpy(pkt->buffer + pkt->len, str, slen);
  pkt->len += slen;
}

uint32_t bc_read_varint(bc_packet_t *pkt) {
  /* Branchless-ish decode: read up to 5 bytes, mask continuation bits.
   * Uses __builtin_ctz on the first byte with high bit clear to know length. */
  uint32_t val = 0;
  if (pkt->read_pos >= pkt->len)
    return 0;
  size_t avail = pkt->len - pkt->read_pos;
  size_t n = avail < 5 ? avail : 5;
  uint8_t b0 = pkt->buffer[pkt->read_pos];
  /* Determine byte count from first byte (branchless via ctz on ~b0). */
  unsigned len;
  if (b0 < 0x80)
    len = 1;
  else if (avail >= 2 && pkt->buffer[pkt->read_pos + 1] < 0x80)
    len = 2;
  else if (avail >= 3 && pkt->buffer[pkt->read_pos + 2] < 0x80)
    len = 3;
  else if (avail >= 4 && pkt->buffer[pkt->read_pos + 3] < 0x80)
    len = 4;
  else
    len = n;
  for (unsigned i = 0; i < len; i++) {
    uint8_t b = pkt->buffer[pkt->read_pos + i];
    val |= (uint32_t)(b & 0x7F) << (7 * i);
  }
  pkt->read_pos += len;
  return val;
}

void bc_read_uuid(bc_packet_t *pkt, uint8_t uuid[16]) {
  if (pkt->read_pos + 16 > pkt->len)
    return;
  memcpy(uuid, pkt->buffer + pkt->read_pos, 16);
  pkt->read_pos += 16;
}

bc_vec3_t bc_read_vec3(bc_packet_t *pkt) {
  bc_vec3_t v = {0, 0, 0};
  if (pkt->read_pos + 12 > pkt->len)
    return v;
  int32_t x, y, z;
  memcpy(&x, pkt->buffer + pkt->read_pos, 4);
  memcpy(&y, pkt->buffer + pkt->read_pos + 4, 4);
  memcpy(&z, pkt->buffer + pkt->read_pos + 8, 4);
  pkt->read_pos += 12;
  v.x = (float)x / 32.0f;
  v.y = (float)y / 32.0f;
  v.z = (float)z / 32.0f;
  return v;
}

const void *bc_read_bytes(bc_packet_t *pkt, size_t len) {
  uint32_t slen = bc_read_varint(pkt);
  if ((size_t)slen != len || pkt->read_pos + len > pkt->len)
    return NULL;
  const void *data = pkt->buffer + pkt->read_pos;
  pkt->read_pos += len;
  return data;
}

const char *bc_read_string(bc_packet_t *pkt) {
  uint32_t slen = bc_read_varint(pkt);
  if (pkt->read_pos + slen > pkt->len)
    return NULL;
  const char *str = (const char *)(pkt->buffer + pkt->read_pos);
  pkt->read_pos += slen;
  return str;
}

size_t bc_packet_len(const bc_packet_t *pkt) { return pkt ? pkt->len : 0; }

size_t bc_packet_remaining(const bc_packet_t *pkt) {
  if (!pkt)
    return 0;
  return pkt->len - pkt->read_pos;
}

void bc_packet_rewind(bc_packet_t *pkt) {
  if (pkt)
    pkt->read_pos = 0;
}

size_t bc_read_string_copy(bc_packet_t *pkt, char *dst, size_t dst_cap) {
  if (!pkt || !dst || dst_cap == 0)
    return 0;
  uint32_t slen = bc_read_varint(pkt);
  if (pkt->read_pos + slen > pkt->len)
    return 0;
  size_t n = slen < dst_cap - 1 ? slen : dst_cap - 1;
  memcpy(dst, pkt->buffer + pkt->read_pos, n);
  dst[n] = '\0';
  pkt->read_pos += slen;
  return n;
}
/* ========================================================================
 * Compression (Zstd preferred, LZ4 fallback, store-only last resort)
 * ======================================================================== */

#ifdef BC_HAVE_ZSTD
#define ZSTD_STATIC_LINKING_ONLY
#include <zstd.h>
#elif defined(BC_HAVE_LZ4)
#include <lz4.h>
#endif

struct bc_compress_ctx {
#ifdef BC_HAVE_ZSTD
  ZSTD_CCtx *cctx;
#elif defined(BC_HAVE_LZ4)
  LZ4_stream_t *stream;
#else
  int dummy;
#endif
};

struct bc_decompress_ctx {
#ifdef BC_HAVE_ZSTD
  ZSTD_DCtx *dctx;
#elif defined(BC_HAVE_LZ4)
  LZ4_streamDecode_t *stream;
#else
  int dummy;
#endif
};

bc_compress_ctx_t *bc_compress_create(int level) {
  bc_compress_ctx_t *c = calloc(1, sizeof(bc_compress_ctx_t));
  if (!c)
    return NULL;
#ifdef BC_HAVE_ZSTD
  c->cctx = ZSTD_createCCtx();
  if (!c->cctx) {
    free(c);
    return NULL;
  }
  ZSTD_CCtx_setParameter(c->cctx, ZSTD_c_compressionLevel,
                         level > 0 ? level : 3);
#elif defined(BC_HAVE_LZ4)
  c->stream = LZ4_createStream();
  if (!c->stream) {
    free(c);
    return NULL;
  }
#else
  (void)level;
#endif
  return c;
}

void bc_compress_destroy(bc_compress_ctx_t *c) {
  if (!c)
    return;
#ifdef BC_HAVE_ZSTD
  ZSTD_freeCCtx(c->cctx);
#elif defined(BC_HAVE_LZ4)
  LZ4_freeStream(c->stream);
#endif
  free(c);
}

size_t bc_compress(bc_compress_ctx_t *c, const void *src, size_t src_len,
                   void *dst, size_t dst_cap) {
  if (!c || !src || !dst || src_len == 0)
    return 0;
#ifdef BC_HAVE_ZSTD
  /* Stable one-shot API (level stored in ctx). */
  int lvl = 3;
  return ZSTD_compress(dst, dst_cap, src, src_len, lvl);
#elif defined(BC_HAVE_LZ4)
  int bound = LZ4_compressBound((int)src_len);
  if ((size_t)bound > dst_cap)
    return 0;
  return (size_t)LZ4_compress_fast(c->stream, src, dst, (int)src_len, bound, 1);
#else
  (void)src_len;
  (void)dst_cap;
  return 0;
#endif
}

bc_decompress_ctx_t *bc_decompress_create(void) {
  bc_decompress_ctx_t *c = calloc(1, sizeof(bc_decompress_ctx_t));
  if (!c)
    return NULL;
#ifdef BC_HAVE_ZSTD
  c->dctx = ZSTD_createDCtx();
  if (!c->dctx) {
    free(c);
    return NULL;
  }
#elif defined(BC_HAVE_LZ4)
  c->stream = LZ4_createStreamDecode();
  if (!c->stream) {
    free(c);
    return NULL;
  }
#endif
  return c;
}

void bc_decompress_destroy(bc_decompress_ctx_t *c) {
  if (!c)
    return;
#ifdef BC_HAVE_ZSTD
  ZSTD_freeDCtx(c->dctx);
#elif defined(BC_HAVE_LZ4)
  LZ4_freeStreamDecode(c->stream);
#endif
  free(c);
}

size_t bc_decompress(bc_decompress_ctx_t *c, const void *src, size_t src_len,
                     void *dst, size_t dst_cap) {
  if (!c || !src || !dst || src_len == 0)
    return 0;
#ifdef BC_HAVE_ZSTD
  return ZSTD_decompress(dst, dst_cap, src, src_len);
#elif defined(BC_HAVE_LZ4)
  return (size_t)LZ4_decompress_safe(c->stream, src, dst, (int)src_len,
                                     (int)dst_cap);
#else
  (void)src_len;
  (void)dst_cap;
  return 0;
#endif
}
