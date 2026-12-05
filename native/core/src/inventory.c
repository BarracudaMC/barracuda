/*
 * Barracuda Core - Inventory
 * 36 main slots + 4 armor + 1 offhand. SoA item stacks (id + count).
 * O(1) get/set, O(n) add (n=41). No allocation in hot path.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <stdlib.h>
#include <string.h>

#define BC_INV_MAIN 36
#define BC_INV_ARMOR 4
#define BC_INV_OFFHAND 1
#define BC_INV_TOTAL (BC_INV_MAIN + BC_INV_ARMOR + BC_INV_OFFHAND)

struct bc_inventory {
  bc_item_t slots[BC_INV_TOTAL];
};

bc_inventory_t *bc_inventory_create(void) {
  bc_inventory_t *inv = calloc(1, sizeof(bc_inventory_t));
  return inv;
}

void bc_inventory_destroy(bc_inventory_t *inv) { free(inv); }

int bc_inventory_get(const bc_inventory_t *inv, int slot, bc_item_t *out) {
  if (!inv || !out || slot < 0 || slot >= BC_INV_TOTAL)
    return 0;
  *out = inv->slots[slot];
  return out->id != 0 ? 1 : 0;
}

void bc_inventory_set(bc_inventory_t *inv, int slot, uint16_t id,
                      uint8_t count) {
  if (!inv || slot < 0 || slot >= BC_INV_TOTAL)
    return;
  inv->slots[slot].id = id;
  inv->slots[slot].count = count;
  inv->slots[slot].flags = 0;
}

void bc_inventory_clear(bc_inventory_t *inv) {
  if (!inv)
    return;
  memset(inv->slots, 0, sizeof(inv->slots));
}

int bc_inventory_add(bc_inventory_t *inv, uint16_t id, uint8_t count) {
  if (!inv || id == 0)
    return count;
  /* Fill existing stacks first. */
  for (int i = 0; i < BC_INV_TOTAL && count > 0; i++) {
    if (inv->slots[i].id == id && inv->slots[i].count < 64) {
      uint8_t add = (count + inv->slots[i].count > 64)
                        ? (uint8_t)(64 - inv->slots[i].count)
                        : count;
      inv->slots[i].count += add;
      count -= add;
    }
  }
  /* Then empty slots. */
  for (int i = 0; i < BC_INV_TOTAL && count > 0; i++) {
    if (inv->slots[i].id == 0) {
      uint8_t put = count > 64 ? 64 : count;
      inv->slots[i].id = id;
      inv->slots[i].count = put;
      count -= put;
    }
  }
  return count; /* leftover */
}

int bc_inventory_count(const bc_inventory_t *inv, uint16_t id) {
  if (!inv)
    return 0;
  int n = 0;
  for (int i = 0; i < BC_INV_TOTAL; i++) {
    if (inv->slots[i].id == id)
      n += inv->slots[i].count;
  }
  return n;
}

int bc_inventory_size(void) { return BC_INV_TOTAL; }