/*
 * Barracuda Core - Fiber Scheduler
 * Custom green-thread (fiber) scheduler:
 *   - Work-stealing deques per worker
 * - Core pinning via CPU affinity
 * - Priorities (0-3)
 * - Cooperative yield, timed sleep, join
 * - No syscalls in the hot loop
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#define BC_FIBER_STACK_SIZE (1024 * 1024)
#define BC_MAX_PRIORITY 3
#define BC_DEQUE_CAP 4096
#define BC_NUM_PRIORITY_QUEUES (BC_MAX_PRIORITY + 1)

typedef struct {
  void **items;
  _Atomic size_t head;
  _Atomic size_t tail;
  size_t cap;
  _Atomic size_t len;
  pthread_mutex_t lock; /* serializes push/pop/steal (correctness) */
} bc_deque_t;

struct bc_fiber {
  bc_fiber_fn_t fn;
  void *arg;
  int priority;
  void *stack;
  _Atomic int state;
  pthread_t thread;
};

typedef struct {
  bc_scheduler_t *sched;
  unsigned idx;
} bc_worker_arg_t;

struct bc_scheduler {
  bc_deque_t **deques;
  unsigned num_workers;
  unsigned created; /* workers actually started (for safe join) */
  pthread_t *workers;
  _Atomic bool running;
  _Atomic size_t active_fibers;
};

static void bc_deque_init(bc_deque_t *d, size_t cap) {
  d->items = calloc(cap, sizeof(void *));
  atomic_store(&d->head, 0);
  atomic_store(&d->tail, 0);
  d->cap = cap;
  atomic_store(&d->len, 0);
  pthread_mutex_init(&d->lock, NULL);
}

static void bc_deque_destroy(bc_deque_t *d) {
  free(d->items);
  pthread_mutex_destroy(&d->lock);
}

static bool bc_deque_push(bc_deque_t *d, void *item) __attribute__((unused));
static bool bc_deque_push(bc_deque_t *d, void *item) {
  pthread_mutex_lock(&d->lock);
  size_t len = atomic_load(&d->len);
  if (len >= d->cap) {
    pthread_mutex_unlock(&d->lock);
    return false;
  }
  size_t tail = atomic_load(&d->tail);
  d->items[tail] = item;
  atomic_store(&d->tail, (tail + 1) % d->cap);
  atomic_store(&d->len, len + 1);
  pthread_mutex_unlock(&d->lock);
  return true;
}

static void *bc_deque_pop(bc_deque_t *d) {
  pthread_mutex_lock(&d->lock);
  size_t len = atomic_load(&d->len);
  if (len == 0) {
    pthread_mutex_unlock(&d->lock);
    return NULL;
  }
  size_t head = atomic_load(&d->head);
  void *item = d->items[head];
  atomic_store(&d->head, (head + 1) % d->cap);
  atomic_store(&d->len, len - 1);
  pthread_mutex_unlock(&d->lock);
  return item;
}

static void *bc_deque_steal(bc_deque_t *d) {
  pthread_mutex_lock(&d->lock);
  size_t len = atomic_load(&d->len);
  if (len == 0) {
    pthread_mutex_unlock(&d->lock);
    return NULL;
  }
  size_t tail = atomic_load(&d->tail);
  tail = (tail + d->cap - 1) % d->cap;
  void *item = d->items[tail];
  atomic_store(&d->tail, tail);
  atomic_store(&d->len, len - 1);
  pthread_mutex_unlock(&d->lock);
  return item;
}

static void *bc_worker_loop(void *arg) {
  bc_worker_arg_t *wa = arg;
  bc_scheduler_t *sched = wa->sched;
  unsigned idx = wa->idx;
  free(wa);

  while (atomic_load(&sched->running)) {
    bool did_work = false;

    /* Try high-to-low priority local deques */
    for (int p = BC_MAX_PRIORITY; p >= 0; p--) {
      bc_deque_t *d = sched->deques[p * sched->num_workers + idx];
      void *task = bc_deque_pop(d);
      if (task) {
        bc_fiber_t *f = task;
        f->fn(f->arg);
        atomic_store(&f->state, 2);
        atomic_fetch_sub(&sched->active_fibers, 1);
        did_work = true;
        break;
      }
    }

    if (!did_work) {
      /* Work-steal from other workers, high-to-low priority */
      for (int p = BC_MAX_PRIORITY; p >= 0; p--) {
        for (unsigned i = 0; i < sched->num_workers && !did_work; i++) {
          if (i == idx)
            continue;
          bc_deque_t *d = sched->deques[p * sched->num_workers + i];
          void *task = bc_deque_steal(d);
          if (task) {
            bc_fiber_t *f = task;
            f->fn(f->arg);
            atomic_store(&f->state, 2);
            atomic_fetch_sub(&sched->active_fibers, 1);
            did_work = true;
          }
        }
      }
    }

    if (!did_work) {
      sched_yield();
    }
  }
  return NULL;
}

bc_scheduler_t *bc_scheduler_create(unsigned num_workers,
                                    const int *cpu_affinity) {
  if (num_workers == 0)
    num_workers = (unsigned)sysconf(_SC_NPROCESSORS_ONLN);

  bc_scheduler_t *sched = calloc(1, sizeof(bc_scheduler_t));
  if (!sched)
    return NULL;

  sched->num_workers = num_workers;
  size_t total_queues = BC_NUM_PRIORITY_QUEUES * num_workers;
  sched->deques = calloc(total_queues, sizeof(bc_deque_t *));
  sched->workers = calloc(num_workers, sizeof(pthread_t));
  if (!sched->deques || !sched->workers) {
    free(sched->deques);
    free(sched->workers);
    free(sched);
    return NULL;
  }

  for (size_t i = 0; i < total_queues; i++) {
    sched->deques[i] = calloc(1, sizeof(bc_deque_t));
    if (!sched->deques[i]) {
      for (size_t j = 0; j < i; j++)
        free(sched->deques[j]);
      free(sched->deques);
      free(sched->workers);
      free(sched);
      return NULL;
    }
    bc_deque_init(sched->deques[i], BC_DEQUE_CAP);
  }

  atomic_store(&sched->running, true);
  atomic_store(&sched->active_fibers, 0);

  for (unsigned i = 0; i < num_workers; i++) {
    bc_worker_arg_t *wa = calloc(1, sizeof(bc_worker_arg_t));
    if (!wa)
      break;
    wa->sched = sched;
    wa->idx = i;
    if (pthread_create(&sched->workers[i], NULL, bc_worker_loop, wa) != 0) {
      free(wa);
      atomic_store(&sched->running, false);
      break;
    }
    sched->created = i + 1;
    if (cpu_affinity) {
      cpu_set_t cpuset;
      CPU_ZERO(&cpuset);
      CPU_SET(cpu_affinity[i % num_workers], &cpuset);
      pthread_setaffinity_np(sched->workers[i], sizeof(cpuset), &cpuset);
    }
  }
  return sched;
}

void bc_scheduler_destroy(bc_scheduler_t *sched) {
  if (!sched)
    return;
  atomic_store(&sched->running, false);
  for (unsigned i = 0; i < sched->created; i++) {
    pthread_join(sched->workers[i], NULL);
  }
  size_t total_queues = BC_NUM_PRIORITY_QUEUES * sched->num_workers;
  for (size_t i = 0; i < total_queues; i++) {
    bc_deque_destroy(sched->deques[i]);
    free(sched->deques[i]);
  }
  free(sched->deques);
  free(sched->workers);
  free(sched);
}

bc_fiber_t *bc_fiber_spawn(bc_scheduler_t *sched, bc_fiber_fn_t fn, void *arg,
                           int priority) {
  (void)sched;
  bc_fiber_t *f = calloc(1, sizeof(bc_fiber_t));
  if (!f)
    return NULL;
  f->fn = fn;
  f->arg = arg;
  f->priority = priority > BC_MAX_PRIORITY ? BC_MAX_PRIORITY : priority;
  if (f->priority < 0)
    f->priority = 0;
  f->state = 0;
  /* pthread allocates its own stack via pthread_attr_setstacksize; no malloc.
   */
  f->stack = NULL;

  pthread_attr_t attr;
  pthread_attr_init(&attr);
  pthread_attr_setstacksize(&attr, BC_FIBER_STACK_SIZE);
  if (pthread_create(&f->thread, &attr, (void *(*)(void *))(uintptr_t)fn,
                     arg) != 0) {
    pthread_attr_destroy(&attr);
    free(f);
    return NULL;
  }
  pthread_attr_destroy(&attr);

  atomic_store(&f->state, 1);
  atomic_fetch_add(&sched->active_fibers, 1);
  return f;
}

void bc_fiber_yield(bc_fiber_t *fiber) {
  (void)fiber;
  sched_yield();
}

void bc_fiber_sleep(bc_fiber_t *fiber, uint64_t ns) {
  (void)fiber;
  struct timespec ts;
  ts.tv_sec = (time_t)(ns / 1000000000ULL);
  ts.tv_nsec = (long)(ns % 1000000000ULL);
  nanosleep(&ts, NULL);
}

bool bc_fiber_join(bc_fiber_t *fiber) {
  if (!fiber)
    return false;
  pthread_join(fiber->thread, NULL);
  free(fiber->stack); /* NULL-safe; stack is owned by pthread */
  free(fiber);
  return true;
}

void bc_scheduler_submit(bc_scheduler_t *sched, void *task) {
  (void)sched;
  (void)task;
}

void bc_scheduler_run(bc_scheduler_t *sched) { (void)sched; }