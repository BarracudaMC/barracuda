#include "barracuda/core.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>

int main(void) {
  bc_vec3_t a = {1.0f, 2.0f, 3.0f};
  bc_vec3_t b = {4.0f, 5.0f, 6.0f};

  bc_vec3_t s = bc_vec3_add(a, b);
  (void)s;
  assert(s.x == 5.0f && s.y == 7.0f && s.z == 9.0f);

  bc_vec3_t d = bc_vec3_sub(b, a);
  (void)d;
  assert(d.x == 3.0f && d.y == 3.0f && d.z == 3.0f);

  float dot = bc_vec3_dot(a, b);
  (void)dot;
  assert(dot == 32.0f); /* 1*4 + 2*5 + 3*6 */

  float len = bc_vec3_len(a);
  (void)len;
  assert(fabsf(len - sqrtf(14.0f)) < 0.001f);

  bc_aabb_t box = {{0, 0, 0}, {10, 10, 10}};
  (void)box;
  assert(bc_aabb_contains(box, (bc_vec3_t){5, 5, 5}));
  assert(!bc_aabb_contains(box, (bc_vec3_t){15, 5, 5}));

  bc_aabb_t box2 = {{5, 5, 5}, {15, 15, 15}};
  (void)box2;
  assert(bc_aabb_intersects(box, box2));

  printf("math_test: PASS\n");
  return 0;
}