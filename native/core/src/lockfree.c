/*
 * Barracuda Core - Lock-Free MPSC Queue
 * Multi-producer single-consumer lock-free queue for cross-thread
 * message passing between network fibers and the engine.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <pthread.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>

struct bc_mpsc_queue {
  void **buffer;
  _Atomic size_t head; /* consumer index */
  _Atomic size_t tail; /* producer index */
  size_t cap;
  _Atomic size_t len;
  pthread_mutex_t prod_lock; /* serializes producers (MPSC) */
};

bc_mpsc_queue_t *bc_mpsc_create(size_t cap) {
  if (cap < 2)
    cap = 2;
  bc_mpsc_queue_t *q = calloc(1, sizeof(bc_mpsc_queue_t));
  if (!q)
    return NULL;
  q->buffer = calloc(cap, sizeof(void *));
  if (!q->buffer) {
    free(q);
    return NULL;
  }
  q->cap = cap;
  q->head = 0;
  q->tail = 0;
  atomic_store(&q->len, 0);
  pthread_mutex_init(&q->prod_lock, NULL);
  return q;
}

void bc_mpsc_destroy(bc_mpsc_queue_t *q) {
  if (!q)
    return;
  free(q->buffer);
  pthread_mutex_destroy(&q->prod_lock);
  free(q);
}

bool bc_mpsc_push(bc_mpsc_queue_t *q, void *item) {
  if (!q || !item)
    return false;
  /* Serialize producers so the ring slot + tail update are race-free. The
   * single consumer never takes this lock, so pop stays lock-free. */
  pthread_mutex_lock(&q->prod_lock);
  size_t tail = atomic_load(&q->tail);
  size_t len = atomic_load(&q->len);
  if (len >= q->cap - 1) {
    pthread_mutex_unlock(&q->prod_lock);
    return false; /* full - apply backpressure (one slot reserved) */
  }
  q->buffer[tail % q->cap] = item;
  atomic_store(&q->tail, tail + 1);
  atomic_store(&q->len, len + 1);
  pthread_mutex_unlock(&q->prod_lock);
  return true;
}

void *bc_mpsc_pop(bc_mpsc_queue_t *q) {
  if (!q)
    return NULL;
  size_t len = atomic_load(&q->len);
  if (len == 0)
    return NULL;
  size_t head = atomic_load(&q->head);
  void *item = q->buffer[head % q->cap];
  atomic_store(&q->head, head + 1);
  atomic_store(&q->len, len - 1);
  return item;
}

size_t bc_mpsc_len(bc_mpsc_queue_t *q) {
  if (!q)
    return 0;
  return atomic_load(&q->len);
}