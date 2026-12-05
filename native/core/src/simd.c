/*
 * Barracuda SIMD Math - scalar reference with optional AVX2/NEON paths.
 */

#include "barracuda/simd.h"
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
};

static inline bool bc_block_is_solid(uint8_t block) { return block != 0; }

bc_chunk_mesh_t *bc_mesh_generate(const uint8_t *blocks, int width, int height,
                                  int depth) {
  bc_chunk_mesh_t *mesh = calloc(1, sizeof(bc_chunk_mesh_t));
  if (!mesh)
    return NULL;

  size_t max_indices = (size_t)width * height * depth * 6 * 6;
  mesh->indices = malloc(max_indices * sizeof(uint32_t));
  mesh->vertices = malloc(max_indices * 3 * sizeof(float));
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
        if (!bc_block_is_solid(blocks[idx]))
          continue;

        for (int f = 0; f < 6; f++) {
          int nx = x + dx[f], ny = y + dy[f], nz = z + dz[f];
          bool neighbor_solid = false;
          if (nx >= 0 && nx < width && ny >= 0 && ny < height && nz >= 0 &&
              nz < depth) {
            size_t nidx = (size_t)nz * width * height + (size_t)ny * width + nx;
            neighbor_solid = bc_block_is_solid(blocks[nidx]);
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
  if (!mesh)
    return;
  free(mesh->indices);
  free(mesh->vertices);
  free(mesh);
}