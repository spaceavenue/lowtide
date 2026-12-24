#pragma once

#include <stddef.h>
#include <stdint.h>

typedef void (*lt_samples_fn)(const float *samples, size_t count, void *user);

struct lt_capture *lt_capture_new(lt_samples_fn on_samples, void *user,
                                  uint32_t rate);
int lt_capture_run(struct lt_capture *c);   /* blocks until quit */
void lt_capture_quit(struct lt_capture *c); /* call from another thread */
void lt_capture_free(struct lt_capture *c);
