#ifndef BARRACUDA_SIMD_H
#define BARRACUDA_SIMD_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Barracuda SIMD Math
 * Vector / AABB math and chunk meshing with AVX2/NEON runtime dispatch and a
 * scalar fallback. Hot path: entity ticking, collision, chunk generation.
 */

typedef struct {
  float x, y, z;
} bc_vec3_t;
typedef struct {
  float x, y, z, w;
} bc_vec4_t;
typedef struct {
  bc_vec3_t min, max;
} bc_aabb_t;

/* Vector ops */
bc_vec3_t bc_vec3_add(bc_vec3_t a, bc_vec3_t b);
bc_vec3_t bc_vec3_sub(bc_vec3_t a, bc_vec3_t b);
bc_vec3_t bc_vec3_scale(bc_vec3_t v, float s);
float bc_vec3_dot(bc_vec3_t a, bc_vec3_t b);
bc_vec3_t bc_vec3_cross(bc_vec3_t a, bc_vec3_t b);
float bc_vec3_len(bc_vec3_t v);
bc_vec3_t bc_vec3_norm(bc_vec3_t v);
float bc_vec3_dist(bc_vec3_t a, bc_vec3_t b);
float bc_vec3_dist_sq(bc_vec3_t a, bc_vec3_t b);

/* AABB */
bool bc_aabb_intersects(bc_aabb_t a, bc_aabb_t b);
bool bc_aabb_contains(bc_aabb_t a, bc_vec3_t p);

/* Chunk meshing (face culling). Returns malloc'd mesh; free with
 * bc_mesh_destroy. */
typedef struct bc_chunk_mesh bc_chunk_mesh_t;
bc_chunk_mesh_t *bc_mesh_generate(const uint8_t *blocks, int width, int height,
                                  int depth);
void bc_mesh_destroy(bc_chunk_mesh_t *mesh);

#ifdef __cplusplus
}
#endif

#endif /* BARRACUDA_SIMD_H */