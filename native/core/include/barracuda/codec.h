#ifndef BARRACUDA_CODEC_H
#define BARRACUDA_CODEC_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Barracuda Codec
 * Zero-copy binary packet (de)serialization with SIMD-friendly VarInt.
 * Layout-compatible with the Minecraft protocol for drop-in use.
 */

typedef struct {
  float x, y, z;
} bc_vec3_t;
typedef struct bc_packet bc_packet_t;

/* Create a packet over `buffer` (borrowed) or a new internal buffer when
 * `buffer` is NULL (capacity `cap`). */
bc_packet_t *bc_packet_create(void *buffer, size_t cap, bc_allocator_t *alloc);
void bc_packet_destroy(bc_packet_t *pkt);

/* Write */
void bc_write_varint(bc_packet_t *pkt, uint32_t val);
void bc_write_uuid(bc_packet_t *pkt, const uint8_t uuid[16]);
void bc_write_vec3(bc_packet_t *pkt, bc_vec3_t v);
void bc_write_bytes(bc_packet_t *pkt, const void *data, size_t len);
void bc_write_string(bc_packet_t *pkt, const char *str);

/* Read (zero-copy: returned pointers alias the internal buffer) */
uint32_t bc_read_varint(bc_packet_t *pkt);
void bc_read_uuid(bc_packet_t *pkt, uint8_t uuid[16]);
bc_vec3_t bc_read_vec3(bc_packet_t *pkt);
const void *bc_read_bytes(bc_packet_t *pkt, size_t len);
const char *bc_read_string(bc_packet_t *pkt);

/* Current write length / remaining readable bytes. */
size_t bc_packet_len(const bc_packet_t *pkt);
size_t bc_packet_remaining(const bc_packet_t *pkt);

/* Reset the read cursor to the start (read back what was written). */
void bc_packet_rewind(bc_packet_t *pkt);

#ifdef __cplusplus
}
#endif

#endif /* BARRACUDA_CODEC_H */