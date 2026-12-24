#include <pipewire/pipewire.h>
#include <spa/param/audio/format-utils.h>
#include <stdint.h>
#include <stdlib.h>

#include "shim.h"

struct lt_capture {
  struct pw_main_loop *loop;
  struct spa_source *quit_event;
  lt_samples_fn on_samples;
  void *user;
  struct pw_stream *stream;
  int failed;
  uint32_t rate;
};

static void on_quit(void *data, uint64_t count) {
  (void)count;
  struct lt_capture *c = data;
  pw_main_loop_quit(c->loop);
}

static void on_process(void *data) {
  struct lt_capture *c = data;
  struct pw_buffer *b = pw_stream_dequeue_buffer(c->stream);
  if (b == NULL) {
    return;
  }
  struct spa_data *d = &b->buffer->datas[0];
  if (d->data == NULL) {
    pw_stream_queue_buffer(c->stream, b);
    return;
  }
  uint32_t offset = d->chunk->offset;
  const float *samples = (const float *)((const char *)d->data + offset);
  c->on_samples(samples, d->chunk->size / sizeof(float), c->user);

  pw_stream_queue_buffer(c->stream, b);
}

static void on_state_changed(void *data, enum pw_stream_state old,
                             enum pw_stream_state state, const char *error) {
  (void)old;
  (void)error;
  struct lt_capture *c = data;
  if (state == PW_STREAM_STATE_ERROR) {
    c->failed = 1;
    pw_main_loop_quit(c->loop);
  }
}

static const struct pw_stream_events stream_events = {
    PW_VERSION_STREAM_EVENTS,
    .state_changed = on_state_changed,
    .process = on_process,
};

static int connect_stream(struct lt_capture *c) {
  struct pw_properties *props =
      pw_properties_new(PW_KEY_MEDIA_TYPE, "Audio", PW_KEY_MEDIA_CATEGORY,
                        "Capture", PW_KEY_STREAM_CAPTURE_SINK, "true", NULL);
  c->stream = pw_stream_new_simple(pw_main_loop_get_loop(c->loop), "lowtide",
                                   props, &stream_events, c);
  if (c->stream == NULL) {
    return -1;
  }

  uint8_t buffer[1024];
  struct spa_pod_builder builder = SPA_POD_BUILDER_INIT(buffer, sizeof(buffer));
  struct spa_audio_info_raw info =
      SPA_AUDIO_INFO_RAW_INIT(.format = SPA_AUDIO_FORMAT_F32, .rate = c->rate,
                              .channels = 2,
                              .position = {SPA_AUDIO_CHANNEL_FL,
                                           SPA_AUDIO_CHANNEL_FR});
  const struct spa_pod *params[1];
  params[0] = spa_format_audio_raw_build(&builder, SPA_PARAM_EnumFormat, &info);

  return pw_stream_connect(
      c->stream, PW_DIRECTION_INPUT, PW_ID_ANY,
      PW_STREAM_FLAG_AUTOCONNECT | PW_STREAM_FLAG_MAP_BUFFERS, params, 1);
}

struct lt_capture *lt_capture_new(lt_samples_fn on_samples, void *user,
                                  uint32_t rate) {
  struct lt_capture *c = calloc(1, sizeof *c);
  if (c == NULL) {
    return NULL;
  }
  c->on_samples = on_samples;
  c->user = user;
  c->rate = rate;

  pw_init(NULL, NULL);
  c->loop = pw_main_loop_new(NULL);
  if (c->loop == NULL) {
    lt_capture_free(c);
    return NULL;
  }
  c->quit_event = pw_loop_add_event(pw_main_loop_get_loop(c->loop), on_quit, c);
  if (c->quit_event == NULL) {
    lt_capture_free(c);
    return NULL;
  }
  if (connect_stream(c) < 0) {
    lt_capture_free(c);
    return NULL;
  }
  return c;
}

int lt_capture_run(struct lt_capture *c) {
  int res = pw_main_loop_run(c->loop);
  if (c->failed == 1) {
    return -1;
  }
  return res;
}

void lt_capture_quit(struct lt_capture *c) {
  pw_loop_signal_event(pw_main_loop_get_loop(c->loop), c->quit_event);
}

void lt_capture_free(struct lt_capture *c) {
  if (c->stream != NULL) {
    pw_stream_destroy(c->stream);
  }
  if (c->loop != NULL) {
    pw_main_loop_destroy(c->loop);
  }
  pw_deinit();
  free(c);
}
