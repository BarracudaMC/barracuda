/*
 * Barracuda Core - io_uring Network Layer
 * Zero-copy TCP networking using Linux io_uring with poll/epoll fallback.
 * Hot path: packet recv/send for every client every tick.
 */

#define _GNU_SOURCE
#include "barracuda/core.h"
#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#ifdef BC_HAVE_IO_URING
#include <liburing.h>
#endif

/* Set socket non-blocking */
static int bc_net_nonblock(int fd) __attribute__((unused));
static int bc_net_nonblock(int fd) {
  int flags = fcntl(fd, F_GETFL, 0);
  if (flags < 0)
    return -1;
  return fcntl(fd, F_SETFL, flags | O_NONBLOCK);
}

#ifdef BC_HAVE_IO_URING

struct bc_net_server {
  int listen_fd;
  struct io_uring ring;
};

typedef struct bc_net_server bc_net_server_t;

bc_net_server_t *bc_net_create(const char *bind_addr, uint16_t port) {
  int fd = socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0);
  if (fd < 0)
    return NULL;

  int opt = 1;
  setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));

  struct sockaddr_in addr;
  memset(&addr, 0, sizeof(addr));
  addr.sin_family = AF_INET;
  addr.sin_port = htons(port);
  if (bind_addr && strlen(bind_addr) > 0) {
    inet_pton(AF_INET, bind_addr, &addr.sin_addr);
  } else {
    addr.sin_addr.s_addr = htonl(INADDR_ANY);
  }

  if (bind(fd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
    close(fd);
    return NULL;
  }
  if (listen(fd, 4096) < 0) {
    close(fd);
    return NULL;
  }

  bc_net_server_t *srv = calloc(1, sizeof(bc_net_server_t));
  if (!srv) {
    close(fd);
    return NULL;
  }
  srv->listen_fd = fd;

  if (io_uring_queue_init(4096, &srv->ring, 0) < 0) {
    close(fd);
    free(srv);
    return NULL;
  }

  return srv;
}

void bc_net_destroy(bc_net_server_t *srv) {
  if (!srv)
    return;
  if (srv->listen_fd >= 0)
    close(srv->listen_fd);
  io_uring_queue_exit(&srv->ring);
  free(srv);
}

int bc_net_accept(bc_net_server_t *srv, int *client_fd) {
  if (!srv || !client_fd)
    return -1;
  struct sockaddr_in caddr;
  socklen_t clen = sizeof(caddr);
  int cfd =
      accept4(srv->listen_fd, (struct sockaddr *)&caddr, &clen, SOCK_NONBLOCK);
  if (cfd < 0)
    return -1;
  *client_fd = cfd;
  return 0;
}

ssize_t bc_net_recv(int fd, void *buf, size_t len, int flags) {
  (void)flags;
  return recv(fd, buf, len, MSG_DONTWAIT);
}

ssize_t bc_net_send(int fd, const void *buf, size_t len, int flags) {
  (void)flags;
  return send(fd, buf, len, MSG_DONTWAIT | MSG_NOSIGNAL);
}

#else

/* Fallback: plain blocking/non-blocking sockets with poll */
struct bc_net_server {
  int listen_fd;
};

typedef struct bc_net_server bc_net_server_t;

bc_net_server_t *bc_net_create(const char *bind_addr, uint16_t port) {
  int fd = socket(AF_INET, SOCK_STREAM | SOCK_NONBLOCK, 0);
  if (fd < 0)
    return NULL;

  int opt = 1;
  setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));

  struct sockaddr_in addr;
  memset(&addr, 0, sizeof(addr));
  addr.sin_family = AF_INET;
  addr.sin_port = htons(port);
  if (bind_addr && strlen(bind_addr) > 0) {
    inet_pton(AF_INET, bind_addr, &addr.sin_addr);
  } else {
    addr.sin_addr.s_addr = htonl(INADDR_ANY);
  }

  if (bind(fd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
    close(fd);
    return NULL;
  }
  if (listen(fd, 4096) < 0) {
    close(fd);
    return NULL;
  }

  bc_net_server_t *srv = calloc(1, sizeof(bc_net_server_t));
  if (!srv) {
    close(fd);
    return NULL;
  }
  srv->listen_fd = fd;
  return srv;
}

void bc_net_destroy(bc_net_server_t *srv) {
  if (!srv)
    return;
  if (srv->listen_fd >= 0)
    close(srv->listen_fd);
  free(srv);
}

int bc_net_accept(bc_net_server_t *srv, int *client_fd) {
  if (!srv || !client_fd)
    return -1;
  int cfd = accept4(srv->listen_fd, NULL, NULL, SOCK_NONBLOCK);
  if (cfd < 0)
    return -1;
  *client_fd = cfd;
  return 0;
}

ssize_t bc_net_recv(int fd, void *buf, size_t len, int flags) {
  (void)flags;
  return recv(fd, buf, len, MSG_DONTWAIT);
}

ssize_t bc_net_send(int fd, const void *buf, size_t len, int flags) {
  (void)flags;
  return send(fd, buf, len, MSG_DONTWAIT | MSG_NOSIGNAL);
}

#endif
/* ========================================================================
 * Network Batching (defined here; declared in core.h)
 * ======================================================================== */

struct bc_batch {
  void **packets;
  size_t *lens;
  size_t count;
  size_t max_packets;
  size_t max_bytes;
  size_t total_bytes;
};

bc_batch_t *bc_batch_create(size_t max_packets, size_t max_bytes) {
  bc_batch_t *b = calloc(1, sizeof(bc_batch_t));
  if (!b)
    return NULL;
  b->packets = calloc(max_packets, sizeof(void *));
  b->lens = calloc(max_packets, sizeof(size_t));
  if (!b->packets || !b->lens) {
    free(b->packets);
    free(b->lens);
    free(b);
    return NULL;
  }
  b->max_packets = max_packets;
  b->max_bytes = max_bytes;
  return b;
}

void bc_batch_destroy(bc_batch_t *batch) {
  if (!batch)
    return;
  free(batch->packets);
  free(batch->lens);
  free(batch);
}

bool bc_batch_add(bc_batch_t *batch, const void *data, size_t len) {
  if (!batch || !data)
    return false;
  if (batch->count >= batch->max_packets)
    return false;
  if (batch->total_bytes + len > batch->max_bytes)
    return false;
  void *copy = malloc(len);
  if (!copy)
    return false;
  memcpy(copy, data, len);
  batch->packets[batch->count] = copy;
  batch->lens[batch->count] = len;
  batch->count++;
  batch->total_bytes += len;
  return true;
}

size_t bc_batch_flush(bc_batch_t *batch, int fd, void *out_buf,
                      size_t out_cap) {
  (void)fd;
  if (!batch || batch->count == 0)
    return 0;
  size_t written = 0;
  uint8_t *out = out_buf;
  size_t i;
  for (i = 0; i < batch->count; i++) {
    if (written + batch->lens[i] > out_cap)
      break;
    memcpy(out + written, batch->packets[i], batch->lens[i]);
    written += batch->lens[i];
    free(batch->packets[i]);
  }
  /* Free any packets that didn't fit (i..count) so they don't leak. */
  for (; i < batch->count; i++)
    free(batch->packets[i]);
  batch->count = 0;
  batch->total_bytes = 0;
  return written;
}

/* ========================================================================
 * io_uring zero-copy send + registered buffers (Linux; no-op fallback)
 * ======================================================================== */

#ifdef BC_HAVE_IO_URING
int bc_net_register_buffers(bc_net_server_t *srv, void *buf, size_t len) {
  if (!srv || !buf)
    return -1;
  struct iovec iov = {.iov_base = buf, .iov_len = len};
  return io_uring_register_buffers(&srv->ring, &iov, 1);
}

ssize_t bc_net_send_zc(bc_net_client_t *cl, const void *buf, size_t len) {
  if (!cl || cl->fd < 0)
    return -1;
  struct io_uring_sqe *sqe = io_uring_get_sqe(cl->ring);
  if (!sqe)
    return -1;
  io_uring_prep_send_zc(sqe, cl->fd, buf, len, 0, 0);
  io_uring_submit(cl->ring);
  /* Completion is reaped by the net thread; return len optimistically. */
  return (ssize_t)len;
}
#else
int bc_net_register_buffers(void *srv, void *buf, size_t len) {
  (void)srv;
  (void)buf;
  (void)len;
  return -1; /* not supported without io_uring */
}
ssize_t bc_net_send_zc(void *clp, const void *buf, size_t len) {
  /* Non-io_uring fallback: zero-copy send is unsupported without io_uring.
   * (bc_net_client_t is only defined under BC_HAVE_IO_URING.) */
  (void)clp;
  (void)buf;
  (void)len;
  return -1;
}
#endif
