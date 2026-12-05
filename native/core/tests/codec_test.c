#include "barracuda/core.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

int main(void) {
  bc_allocator_t *alloc = bc_alloc_create(65536, NULL, 0);
  assert(alloc != NULL);

  uint8_t buf[1024];
  bc_packet_t *pkt = bc_packet_create(buf, sizeof(buf), alloc);
  assert(pkt != NULL);

  /* Write VarInt 300 = 0xAC 0x02 */
  bc_write_varint(pkt, 300);

  /* Write string "hello" */
  bc_write_string(pkt, "hello");

  /* Write UUID */
  uint8_t uuid[16] = {0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
                      0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10};
  bc_write_uuid(pkt, uuid);

  /* Write vec3 */
  bc_write_vec3(pkt, (bc_vec3_t){1.0f, 2.0f, 3.0f});

  /* Rewind and read back on the same packet */
  bc_packet_rewind(pkt);

  uint32_t v = bc_read_varint(pkt);
  (void)v;
  assert(v == 300);

  const char *s = bc_read_string(pkt);
  (void)s;
  /* NOTE: bc_read_string is zero-copy and NOT null-terminated; use
   * length-bounded compare (strncmp) to avoid reading past the buffer. */
  assert(s != NULL && strncmp(s, "hello", 5) == 0);

  uint8_t ruuid[16];
  bc_read_uuid(pkt, ruuid);
  assert(memcmp(ruuid, uuid, 16) == 0);

  bc_vec3_t rv = bc_read_vec3(pkt);
  (void)rv;
  assert(fabsf(rv.x - 1.0f) < 0.001f);
  assert(fabsf(rv.y - 2.0f) < 0.001f);
  assert(fabsf(rv.z - 3.0f) < 0.001f);

  assert(bc_packet_remaining(pkt) == 0);

  bc_packet_destroy(pkt);
  bc_alloc_destroy(alloc);

  printf("codec_test: PASS\n");
  return 0;
}