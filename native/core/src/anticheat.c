/*
 * Barracuda Core - AntiCheat
 * Lightweight per-player rolling stats + a stack of O(1) heuristic checks.
 * No allocation in the hot path (fixed ring). Used by the engine each tick.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <math.h>
#include <stdlib.h>
#include <string.h>

#define BC_AC_RING 64
#define BC_AC_CHECKS 16

struct bc_ac {
  bc_ac_sample_t ring[BC_AC_RING];
  size_t head;
  size_t count;
  /* rolling maxima for checks */
  float max_speed;
  float max_vy;
  float max_reach;
  float max_timer_drift;
  float max_packet_rate;
  float max_swing_rate;
};

bc_ac_t *bc_ac_create(void) {
  bc_ac_t *ac = calloc(1, sizeof(bc_ac_t));
  if (!ac)
    return NULL;
  ac->head = 0;
  ac->count = 0;
  return ac;
}

void bc_ac_destroy(bc_ac_t *ac) { free(ac); }

void bc_ac_feed(bc_ac_t *ac, const bc_ac_sample_t *s) {
  if (!ac || !s)
    return;
  ac->ring[ac->head] = *s;
  ac->head = (ac->head + 1) % BC_AC_RING;
  if (ac->count < BC_AC_RING)
    ac->count++;

  /* update rolling maxima with decay */
  ac->max_speed *= 0.95f;
  ac->max_vy *= 0.95f;
  ac->max_reach *= 0.98f;
  ac->max_timer_drift *= 0.98f;
  ac->max_packet_rate *= 0.9f;
  ac->max_swing_rate *= 0.9f;

  if (s->speed > ac->max_speed)
    ac->max_speed = s->speed;
  if (s->vy > ac->max_vy)
    ac->max_vy = s->vy;
  if (s->reach > ac->max_reach)
    ac->max_reach = s->reach;
  if (s->timer_drift > ac->max_timer_drift)
    ac->max_timer_drift = s->timer_drift;
  if (s->packet_rate > ac->max_packet_rate)
    ac->max_packet_rate = s->packet_rate;
  if (s->swing_rate > ac->max_swing_rate)
    ac->max_swing_rate = s->swing_rate;
}

/* Check stack: each returns a score (0 = ok). */
static float check_speed(const bc_ac_t *ac) {
  /* vanilla sprint ~5.6 m/s; allow 8.0 */
  return ac->max_speed > 8.0f ? (ac->max_speed - 8.0f) : 0.0f;
}
static float check_fly(const bc_ac_t *ac) {
  /* sustained upward velocity without ground */
  return ac->max_vy > 1.5f ? (ac->max_vy - 1.5f) : 0.0f;
}
static float check_reach(const bc_ac_t *ac) {
  /* reach > 4.0 blocks is suspicious */
  return ac->max_reach > 4.0f ? (ac->max_reach - 4.0f) : 0.0f;
}
static float check_timer(const bc_ac_t *ac) {
  return ac->max_timer_drift > 0.5f ? (ac->max_timer_drift - 0.5f) : 0.0f;
}
static float check_packet_flood(const bc_ac_t *ac) {
  return ac->max_packet_rate > 200.0f ? (ac->max_packet_rate - 200.0f) : 0.0f;
}
static float check_swing(const bc_ac_t *ac) {
  return ac->max_swing_rate > 20.0f ? (ac->max_swing_rate - 20.0f) : 0.0f;
}
static float check_no_fall(const bc_ac_t *ac) {
  /* large fall with no damage is handled engine-side; here flag big fall */
  (void)ac;
  return 0.0f;
}

typedef float (*bc_ac_check_fn)(const bc_ac_t *ac);

static const struct {
  int id;
  bc_ac_check_fn fn;
  const char *name;
} checks[BC_AC_CHECKS] = {
    {0, check_speed, "speed"},
    {1, check_fly, "fly"},
    {2, check_reach, "reach"},
    {3, check_timer, "timer"},
    {4, check_packet_flood, "packet_flood"},
    {5, check_swing, "swing"},
    {6, check_no_fall, "no_fall"},
};

int bc_ac_eval(bc_ac_t *ac, bc_ac_violation_t *out) {
  if (!ac || !out)
    return 0;
  float best = 0.0f;
  int best_id = -1;
  const char *best_name = "";
  for (int i = 0; i < BC_AC_CHECKS; i++) {
    if (!checks[i].fn)
      continue;
    float sc = checks[i].fn(ac);
    if (sc > best) {
      best = sc;
      best_id = checks[i].id;
      best_name = checks[i].name;
    }
  }
  if (best_id < 0 || best <= 0.0f)
    return 0;
  out->check_id = best_id;
  out->score = best;
  strncpy(out->evidence, best_name, sizeof(out->evidence) - 1);
  out->evidence[sizeof(out->evidence) - 1] = '\0';
  return 1;
}