#ifndef BARRACUDA_FIBER_H
#define BARRACUDA_FIBER_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/*
 * Barracuda Fiber Scheduler
 * Custom green-thread (fiber) scheduler with work-stealing deques,
 * core pinning, and priorities. No syscalls in the hot loop.
 */

typedef struct bc_scheduler bc_scheduler_t;
typedef struct bc_fiber bc_fiber_t;

typedef void (*bc_fiber_fn_t)(void *arg);

/* Create a scheduler with `num_workers` workers (0 = auto-detect).
 * `cpu_affinity` is an optional array of CPU indices (may be NULL). */
bc_scheduler_t *bc_scheduler_create(unsigned num_workers,
                                    const int *cpu_affinity);
void bc_scheduler_destroy(bc_scheduler_t *sched);

/* Spawn a fiber. `priority` is clamped to [0, 3]. */
bc_fiber_t *bc_fiber_spawn(bc_scheduler_t *sched, bc_fiber_fn_t fn, void *arg,
                           int priority);

/* Cooperative yield / timed sleep for the calling fiber. */
void bc_fiber_yield(bc_fiber_t *fiber);
void bc_fiber_sleep(bc_fiber_t *fiber, uint64_t ns);

/* Block the calling thread until the fiber completes. */
bool bc_fiber_join(bc_fiber_t *fiber);

#ifdef __cplusplus
}
#endif

#endif /* BARRACUDA_FIBER_H */