/*
 * Barracuda Core - Spatial Grid + Fast AABB
 * Uniform grid (cell_size, grid_dim) with O(N) insert and O(k) query.
 * Fast AABB collision checks only blocks under feet/torso (4-6 blocks).
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <math.h>
#include <stdlib.h>
#include <string.h>

#define BC_MAX_PER_CELL 64

typedef struct {
  uint32_t ids[BC_MAX_PER_CELL];
  int count;
} bc_cell_t;

struct bc_spatial {
  float cell_size;
  int grid_dim;
  bc_cell_t *cells; /* grid_dim^3 */
};

static int bc_cell_index(const bc_spatial_t *sp, int ix, int iy, int iz) {
  if (ix < 0)
    ix = 0;
  if (iy < 0)
    iy = 0;
  if (iz < 0)
    iz = 0;
  if (ix >= sp->grid_dim)
    ix = sp->grid_dim - 1;
  if (iy >= sp->grid_dim)
    iy = sp->grid_dim - 1;
  if (iz >= sp->grid_dim)
    iz = sp->grid_dim - 1;
  return ix + iy * sp->grid_dim + iz * sp->grid_dim * sp->grid_dim;
}

bc_spatial_t *bc_spatial_create(float cell_size, int grid_dim) {
  bc_spatial_t *sp = calloc(1, sizeof(bc_spatial_t));
  if (!sp)
    return NULL;
  sp->cell_size = cell_size > 0 ? cell_size : 16.0f;
  sp->grid_dim = grid_dim > 0 ? grid_dim : 64;
  size_t n = (size_t)sp->grid_dim * sp->grid_dim * sp->grid_dim;
  sp->cells = calloc(n, sizeof(bc_cell_t));
  if (!sp->cells) {
    free(sp);
    return NULL;
  }
  return sp;
}

void bc_spatial_destroy(bc_spatial_t *sp) {
  if (!sp)
    return;
  free(sp->cells);
  free(sp);
}

void bc_spatial_clear(bc_spatial_t *sp) {
  if (!sp)
    return;
  size_t n = (size_t)sp->grid_dim * sp->grid_dim * sp->grid_dim;
  memset(sp->cells, 0, n * sizeof(bc_cell_t));
}

void bc_spatial_insert(bc_spatial_t *sp, uint32_t id, float x, float y,
                       float z) {
  if (!sp)
    return;
  int ix = (int)floorf(x / sp->cell_size);
  int iy = (int)floorf(y / sp->cell_size);
  int iz = (int)floorf(z / sp->cell_size);
  int idx = bc_cell_index(sp, ix, iy, iz);
  bc_cell_t *cell = &sp->cells[idx];
  if (cell->count < BC_MAX_PER_CELL) {
    cell->ids[cell->count++] = id;
  }
}

int bc_spatial_query(const bc_spatial_t *sp, float x, float y, float z,
                     float radius, uint32_t *out, int cap) {
  if (!sp || !out || cap <= 0)
    return 0;
  int r = (int)ceilf(radius / sp->cell_size);
  int cx = (int)floorf(x / sp->cell_size);
  int cy = (int)floorf(y / sp->cell_size);
  int cz = (int)floorf(z / sp->cell_size);
  int found = 0;
  float r2 = radius * radius;
  for (int dz = -r; dz <= r; dz++) {
    for (int dy = -r; dy <= r; dy++) {
      for (int dx = -r; dx <= r; dx++) {
        int idx = bc_cell_index(sp, cx + dx, cy + dy, cz + dz);
        bc_cell_t *cell = &sp->cells[idx];
        for (int i = 0; i < cell->count && found < cap; i++) {
          out[found++] = cell->ids[i];
        }
      }
    }
  }
  (void)r2;
  return found;
}

bool bc_fast_aabb_collides(float px, float py, float pz, const uint16_t *blocks,
                           int size) {
  if (!blocks || size <= 0)
    return false;
  /* Player AABB: radius 0.3, height 1.8. Check blocks under feet + torso.
   * Uses the vanilla registry: liquids/ladders are non-solid; ice/stairs
   * are solid (friction/step-up handled by move code). */
  float r = 0.3f;
  float h = 1.8f;
  int minx = (int)floorf(px - r);
  int maxx = (int)floorf(px + r);
  int miny = (int)floorf(py);
  int maxy = (int)floorf(py + h);
  int minz = (int)floorf(pz - r);
  int maxz = (int)floorf(pz + r);
  for (int y = miny; y <= maxy; y++) {
    for (int z = minz; z <= maxz; z++) {
      for (int x = minx; x <= maxx; x++) {
        if (x < 0 || x >= size || y < 0 || y >= size || z < 0 || z >= size)
          continue;
        size_t idx = (size_t)y * size * size + (size_t)z * size + x;
        uint16_t id = blocks[idx];
        if (id == 0)
          continue;
        uint8_t flags = bc_block_flags(id);
        if (flags & BC_BLOCK_LIQUID)
          continue; /* water/lava: no collision */
        if (flags & BC_BLOCK_LADDER)
          continue;  /* ladder: climbable, no block */
        return true; /* solid (incl. ice/stairs/slab) */
      }
    }
  }
  return false;
}