// The watch's half of the app: passes on the time, health data, buttons and touch, and gives Ruin the screen's memory to
// draw in.
#include <pebble.h>

#include "ruin.h"

#define FRAME_MS 33
#define GLASSES_KEY 1
#define GLASSES_DAY_KEY 2
// Layout goes about 8 KB deep, and the system gives an app a stack of 4 KB.
#define STACK_WORDS (12 * 1024 / sizeof(uint64_t))

static Window *s_window;
static Ruin_t *s_ruin;
static uint64_t *s_stack;
static AppTimer *s_timer;
static time_t s_brewed_at;
static uint32_t s_draws, s_draw_ms, s_draw_most, s_second_most;

static uint32_t now_ms(void) {
  time_t s;
  uint16_t ms;
  time_ms(&s, &ms);
  return (uint32_t)s * 1000 + ms;
}

// The emulator's seconds can run ahead of its milliseconds, which would add one.
static uint32_t since(uint32_t start) {
  return (now_ms() - start) % 1000;
}

// Rust's memory, from the watch's heap. That aligns to 4 bytes and Rust can ask for more, so where a block really starts
// is kept before it.
void *rust_alloc(size_t align, size_t size) {
  char *block = malloc(size + align);
  if (!block) {
    return NULL;
  }
  char *start = block + align - ((uintptr_t)block & (align - 1));
  ((void **)start)[-1] = block;
  return start;
}

void rust_free(void *start) {
  if (start) {
    free(((void **)start)[-1]);
  }
}

// From the Rust crate `psm`: calls a function on another stack, given where that ends.
void rust_psm_on_stack(size_t a, size_t b, void (*f)(size_t a, size_t b), void *stack_end);

static void settle_here(size_t ruin, size_t unused) {
  ruin_settle((Ruin_t *)ruin);
}

// Lays out what has changed, on the bigger stack.
static void settle(void) {
  rust_psm_on_stack((size_t)s_ruin, 0, settle_here, s_stack + STACK_WORDS);
}

// How much of that stack has ever been used, in bytes: it's zeros until then.
static int stack_used(void) {
  size_t unused = 0;
  while (unused < STACK_WORDS && !s_stack[unused]) {
    unused++;
  }
  return (STACK_WORDS - unused) * sizeof(uint64_t);
}

static void draw(Layer *layer, GContext *ctx) {
  GBitmap *screen = graphics_capture_frame_buffer(ctx);
  if (!screen) {
    return;
  }
  uint32_t start = now_ms();
  GRect size = gbitmap_get_bounds(screen);
  uint16_t stride = gbitmap_get_bytes_per_row(screen);
  slice_mut_uint8_t pixels = {gbitmap_get_data(screen), (size_t)stride * size.size.h};
  ruin_draw(s_ruin, pixels, stride);
  uint32_t took = since(start);
  graphics_release_frame_buffer(ctx, screen);
  s_draws++;
  s_draw_ms += took;
  if (took > s_draw_most) {
    s_draw_most = took;
  }
}

static void frame(void *context);

// Draws if something changed.
static void update(void) {
  settle();
  if (ruin_stale(s_ruin)) {
    layer_mark_dirty(window_get_root_layer(s_window));
  }
}

// The same, and keeps frames coming while something moves.
static void wake(void) {
  update();
  if (!s_timer) {
    s_timer = app_timer_register(FRAME_MS, frame, NULL);
  }
}

static void frame(void *context) {
  s_timer = ruin_frame(s_ruin) ? app_timer_register(FRAME_MS, frame, NULL) : NULL;
  update();
}

static void show_time(struct tm *t) {
  char day[8], date[12];
  strftime(day, sizeof(day), "%a", t);
  strftime(date, sizeof(date), "%b ", t);
  snprintf(date + strlen(date), sizeof(date) - strlen(date), "%d", t->tm_mday);
  bool wide = clock_is_24h_style();
  ruin_time(s_ruin, wide ? t->tm_hour : (t->tm_hour + 11) % 12 + 1, t->tm_min, wide, day, date);
}

static void show_health(void) {
#if defined(PBL_HEALTH)
  HealthValue steps = health_service_sum_today(HealthMetricStepCount);
  HealthValue bpm = health_service_peek_current_value(HealthMetricHeartRateRawBPM);
  if (bpm <= 0) {
    // The last minute's, once a minute is over.
    bpm = health_service_peek_current_value(HealthMetricHeartRateBPM);
  }
  ruin_health(s_ruin, steps > 0 ? steps : 0, bpm > 0 ? bpm : 0);
#endif
}

static void health(HealthEventType event, void *context) {
  show_health();
  update();
}

static void tick(struct tm *t, TimeUnits changed);

// Seconds only while tea brews: the watch sleeps longer without them.
static void choose_ticks(void) {
  static TimeUnits s_unit;
  TimeUnits unit = ruin_brewing(s_ruin) ? SECOND_UNIT : MINUTE_UNIT;
  if (unit != s_unit) {
    s_unit = unit;
    s_brewed_at = time(NULL);
    tick_timer_service_subscribe(unit, tick);
  }
}

static void tick(struct tm *t, TimeUnits changed) {
  if (changed & MINUTE_UNIT) {
    show_time(t);
  }
  uint32_t start = now_ms();
  // The clock says how many seconds went by, as a busy watch can miss some of these calls. When it has been set, by a
  // minute or more or back, take it as one.
  time_t now = time(NULL);
  time_t passed = now - s_brewed_at;
  s_brewed_at = now;
  bool ready = ruin_seconds(s_ruin, passed >= 0 && passed < 60 ? passed : 1);
  uint32_t took = since(start);
  if (took > s_second_most) {
    s_second_most = took;
  }
  if (ready) {
    vibes_double_pulse();
    light_enable_interaction();
  }
  choose_ticks();
  wake();
}

static void press(uint32_t which) {
  ruin_button(s_ruin, which);
  choose_ticks();
  wake();
}

static void up(ClickRecognizerRef r, void *context) {
  press(0);
}
static void select(ClickRecognizerRef r, void *context) {
  press(1);
}
static void down(ClickRecognizerRef r, void *context) {
  press(2);
}

static void clicks(void *context) {
  window_single_repeating_click_subscribe(BUTTON_ID_UP, 200, up);
  window_single_click_subscribe(BUTTON_ID_SELECT, select);
  window_single_repeating_click_subscribe(BUTTON_ID_DOWN, 200, down);
}

static void touch(const TouchEvent *event, void *context) {
  uint32_t what = event->type == TouchEvent_Touchdown ? 0 : event->type == TouchEvent_Liftoff ? 2 : 1;
  ruin_touch(s_ruin, what, event->x, event->y);
  choose_ticks();
  wake();
}

static void appear(Window *window) {
  touch_service_subscribe(touch, NULL);
}

static void disappear(Window *window) {
  touch_service_unsubscribe();
}

static int today(void) {
  time_t now = time(NULL);
  return localtime(&now)->tm_yday;
}

static void log_memory(const char *when) {
  APP_LOG(APP_LOG_LEVEL_INFO, "%s: heap %d used, %d free, layout stack %d", when, (int)heap_bytes_used(),
          (int)heap_bytes_free(), stack_used());
}

int main(void) {
  uint32_t start = now_ms();
  size_t before = heap_bytes_free();
  bool same_day = persist_read_int(GLASSES_DAY_KEY) == today();
  s_stack = calloc(STACK_WORDS, sizeof(uint64_t));
  if (!s_stack) {
    APP_LOG(APP_LOG_LEVEL_ERROR, "not enough memory");
    return 1;
  }
  s_ruin = ruin_new(same_day ? persist_read_int(GLASSES_KEY) : 0);
  time_t now = time(NULL);
  show_time(localtime(&now));
  show_health();
  settle();
  APP_LOG(APP_LOG_LEVEL_INFO, "first layout: %d ms, Ruin's heap %d", (int)since(start),
          (int)(before - heap_bytes_free()));

  s_window = window_create();
  window_set_background_color(s_window, GColorClear);
  window_set_click_config_provider(s_window, clicks);
  window_set_window_handlers(s_window, (WindowHandlers){.appear = appear, .disappear = disappear});
  layer_set_update_proc(window_get_root_layer(s_window), draw);
  window_stack_push(s_window, false);
  choose_ticks();
#if defined(PBL_HEALTH)
  health_service_events_subscribe(health, NULL);
  // By itself, the watch reads the heart every ten minutes. While the app is open, that's every ten seconds.
  if (!health_service_set_heart_rate_sample_period(10)) {
    APP_LOG(APP_LOG_LEVEL_WARNING, "no heart readings on request");
  }
#endif
  log_memory("started");

  app_event_loop();

#if defined(PBL_HEALTH)
  health_service_set_heart_rate_sample_period(0);
#endif
  log_memory("ending");
  if (s_draws) {
    APP_LOG(APP_LOG_LEVEL_INFO, "%d draws, %d ms on average, %d ms at most; a second of tea, %d ms at most", (int)s_draws,
            (int)(s_draw_ms / s_draws), (int)s_draw_most, (int)s_second_most);
  }
  persist_write_int(GLASSES_KEY, ruin_glasses(s_ruin));
  persist_write_int(GLASSES_DAY_KEY, today());
  window_destroy(s_window);
}
