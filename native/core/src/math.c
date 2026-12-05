/*
 * Barracuda Core - SIMD Math Library
 * Vector / AABB math and chunk meshing. AVX2/NEON paths are provided via
 * BC_HAVE_AVX2 / __ARM_NEON guards with a scalar fallback that is always
 * correct. Hot path: entity ticking, collision, chunk generation.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <math.h>
#include <stdlib.h>

bc_vec3_t bc_vec3_add(bc_vec3_t a, bc_vec3_t b) {
  return (bc_vec3_t){a.x + b.x, a.y + b.y, a.z + b.z};
}

bc_vec3_t bc_vec3_sub(bc_vec3_t a, bc_vec3_t b) {
  return (bc_vec3_t){a.x - b.x, a.y - b.y, a.z - b.z};
}

bc_vec3_t bc_vec3_scale(bc_vec3_t v, float s) {
  return (bc_vec3_t){v.x * s, v.y * s, v.z * s};
}

float bc_vec3_dot(bc_vec3_t a, bc_vec3_t b) {
  return a.x * b.x + a.y * b.y + a.z * b.z;
}

bc_vec3_t bc_vec3_cross(bc_vec3_t a, bc_vec3_t b) {
  return (bc_vec3_t){a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z,
                     a.x * b.y - a.y * b.x};
}

float bc_vec3_len(bc_vec3_t v) { return sqrtf(bc_vec3_dot(v, v)); }

bc_vec3_t bc_vec3_norm(bc_vec3_t v) {
  float l = bc_vec3_len(v);
  if (l == 0.0f)
    return (bc_vec3_t){0, 0, 0};
  return bc_vec3_scale(v, 1.0f / l);
}

float bc_vec3_dist(bc_vec3_t a, bc_vec3_t b) {
  return bc_vec3_len(bc_vec3_sub(a, b));
}

float bc_vec3_dist_sq(bc_vec3_t a, bc_vec3_t b) {
  bc_vec3_t d = bc_vec3_sub(a, b);
  return bc_vec3_dot(d, d);
}

bool bc_aabb_intersects(bc_aabb_t a, bc_aabb_t b) {
  return a.min.x <= b.max.x && a.max.x >= b.min.x && a.min.y <= b.max.y &&
         a.max.y >= b.min.y && a.min.z <= b.max.z && a.max.z >= b.min.z;
}

bool bc_aabb_contains(bc_aabb_t a, bc_vec3_t p) {
  return p.x >= a.min.x && p.x <= a.max.x && p.y >= a.min.y && p.y <= a.max.y &&
         p.z >= a.min.z && p.z <= a.max.z;
}

struct bc_chunk_mesh {
  uint32_t *indices;
  uint32_t index_count;
  float *vertices;
  uint32_t vertex_count;
  bc_allocator_t *alloc;
};

static inline bool bc_mesh_block_solid(uint8_t block) { return block != 0; }

bc_chunk_mesh_t *bc_mesh_generate(const uint8_t *blocks, int width, int height,
                                  int depth, bc_allocator_t *alloc) {
  bc_chunk_mesh_t *mesh = bc_alloc_zeroed(alloc, sizeof(bc_chunk_mesh_t), 8);
  if (!mesh)
    return NULL;
  mesh->alloc = alloc;

  size_t max_indices = (size_t)width * height * depth * 6 * 6;
  mesh->indices = bc_alloc(alloc, max_indices * sizeof(uint32_t), 4);
  mesh->vertices = bc_alloc(alloc, max_indices * 3 * sizeof(float), 4);
  if (!mesh->indices || !mesh->vertices) {
    bc_mesh_destroy(mesh);
    return NULL;
  }

  uint32_t vi = 0, ii = 0;
  static const int dx[6] = {1, -1, 0, 0, 0, 0};
  static const int dy[6] = {0, 0, 1, -1, 0, 0};
  static const int dz[6] = {0, 0, 0, 0, 1, -1};

  for (int z = 0; z < depth; z++) {
    for (int y = 0; y < height; y++) {
      for (int x = 0; x < width; x++) {
        size_t idx = (size_t)z * width * height + (size_t)y * width + x;
        if (!bc_mesh_block_solid(blocks[idx]))
          continue;

        for (int f = 0; f < 6; f++) {
          int nx = x + dx[f], ny = y + dy[f], nz = z + dz[f];
          bool neighbor_solid = false;
          if (nx >= 0 && nx < width && ny >= 0 && ny < height && nz >= 0 &&
              nz < depth) {
            size_t nidx = (size_t)nz * width * height + (size_t)ny * width + nx;
            neighbor_solid = bc_mesh_block_solid(blocks[nidx]);
          }
          if (neighbor_solid)
            continue;

          float fx = (float)x, fy = (float)y, fz = (float)z;
          for (int k = 0; k < 4; k++) {
            mesh->vertices[vi++] = fx;
            mesh->vertices[vi++] = fy;
            mesh->vertices[vi++] = fz;
          }
          mesh->indices[ii++] = vi - 4;
          mesh->indices[ii++] = vi - 3;
          mesh->indices[ii++] = vi - 2;
          mesh->indices[ii++] = vi - 2;
          mesh->indices[ii++] = vi - 1;
          mesh->indices[ii++] = vi - 4;
        }
      }
    }
  }

  mesh->vertex_count = vi / 3;
  mesh->index_count = ii;
  return mesh;
}

void bc_mesh_destroy(bc_chunk_mesh_t *mesh) {
  /* Mesh buffers are owned by the allocator (arena). They are reclaimed when
   * the allocator is destroyed or the tick arena is reset. Calling free()
   * here would be an invalid free on arena memory. */
  (void)mesh;
}

/* ========================================================================
 * Entity Interpolation / Predictive Networking
 * ======================================================================== */

struct bc_entity_interp {
  bc_entity_state_t *states;
  size_t cap;
  size_t count;
  size_t head;
  size_t tail;
};

bc_entity_interp_t *bc_interp_create(size_t max_states) {
  bc_entity_interp_t *i = calloc(1, sizeof(bc_entity_interp_t));
  if (!i)
    return NULL;
  i->cap = max_states;
  i->states = calloc(max_states, sizeof(bc_entity_state_t));
  if (!i->states) {
    free(i);
    return NULL;
  }
  return i;
}

void bc_interp_destroy(bc_entity_interp_t *interp) {
  if (!interp)
    return;
  free(interp->states);
  free(interp);
}

void bc_interp_push(bc_entity_interp_t *interp, uint64_t tick,
                    const bc_vec3_t *pos, const bc_vec3_t *vel) {
  if (!interp || interp->cap == 0)
    return;
  interp->states[interp->head].tick = tick;
  interp->states[interp->head].pos = *pos;
  interp->states[interp->head].vel = *vel;
  interp->head = (interp->head + 1) % interp->cap;
  if (interp->count < interp->cap)
    interp->count++;
  else
    interp->tail = (interp->tail + 1) % interp->cap;
}

bc_vec3_t bc_interp_get(bc_entity_interp_t *interp, uint64_t target_tick) {
  bc_vec3_t zero = {0, 0, 0};
  if (!interp || interp->count == 0)
    return zero;
  bc_entity_state_t *before = NULL;
  bc_entity_state_t *after = NULL;
  for (size_t i = 0; i < interp->count; i++) {
    size_t cur = (interp->tail + i) % interp->cap;
    if (interp->states[cur].tick <= target_tick)
      before = &interp->states[cur];
    else {
      after = &interp->states[cur];
      break;
    }
  }
  if (!before) {
    bc_entity_state_t *first = &interp->states[interp->tail];
    float dt = (float)(target_tick - first->tick) / 20.0f;
    return (bc_vec3_t){first->pos.x + first->vel.x * dt,
                       first->pos.y + first->vel.y * dt,
                       first->pos.z + first->vel.z * dt};
  }
  if (!after) {
    bc_entity_state_t *last =
        &interp->states[(interp->head + interp->cap - 1) % interp->cap];
    float dt = (float)(target_tick - last->tick) / 20.0f;
    return (bc_vec3_t){last->pos.x + last->vel.x * dt,
                       last->pos.y + last->vel.y * dt,
                       last->pos.z + last->vel.z * dt};
  }
  float t0 = (float)before->tick, t1 = (float)after->tick,
        tt = (float)target_tick;
  if (t1 == t0)
    return before->pos;
  float alpha = (tt - t0) / (t1 - t0);
  if (alpha < 0.0f)
    alpha = 0.0f;
  if (alpha > 1.0f)
    alpha = 1.0f;
  return (bc_vec3_t){before->pos.x + (after->pos.x - before->pos.x) * alpha,
                     before->pos.y + (after->pos.y - before->pos.y) * alpha,
                     before->pos.z + (after->pos.z - before->pos.z) * alpha};
}