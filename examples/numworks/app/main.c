/* The calculator's half: keys go to the page, which is in Rust (`../glue`), and what changed goes to the screen. */
#include <eadk.h>

#include "grade.h"

#if PLATFORM_DEVICE
/* What the calculator reads from the file. The icon is `icon.png`. */
const char eadk_app_name[] __attribute__((section(".rodata.eadk_app_name"))) = "Final grade";
const uint32_t eadk_api_level __attribute__((section(".rodata.eadk_api_level"))) = 0;
#endif

/* The page is drawn this much at a time: all of its 150 KB don't fit in memory. */
static eadk_color_t strip[EADK_SCREEN_WIDTH * 16];

/* The page's number for a key, or -1. */
static int key_for(eadk_event_t event) {
  switch (event) {
    case eadk_event_zero: return 0;
    case eadk_event_one: return 1;
    case eadk_event_two: return 2;
    case eadk_event_three: return 3;
    case eadk_event_four: return 4;
    case eadk_event_five: return 5;
    case eadk_event_six: return 6;
    case eadk_event_seven: return 7;
    case eadk_event_eight: return 8;
    case eadk_event_nine: return 9;
    case eadk_event_up: return 10;
    case eadk_event_down:
    case eadk_event_ok:
    case eadk_event_exe: return 11;
    case eadk_event_left: return 12;
    case eadk_event_right: return 13;
    case eadk_event_plus: return 14;
    case eadk_event_minus: return 15;
    case eadk_event_backspace: return 16;
    default: return -1;
  }
}

int main(void) {
  Grade_t *grade = grade_new();
  for (;;) {
    for (;;) {
      Part_t part = grade_draw(grade, (slice_mut_uint16_t){strip, sizeof strip / sizeof *strip});
      if (part.width == 0) break;
      eadk_display_push_rect((eadk_rect_t){part.x, part.y, part.width, part.height}, strip);
    }
    /* Sleeps until there's a key. */
    int32_t timeout = 60 * 1000;
    eadk_event_t event = eadk_event_get(&timeout);
    if (event == eadk_event_back) break;
    int key = key_for(event);
    if (key >= 0) grade_press(grade, (uint8_t)key);
  }
  grade_free(grade);
  return 0;
}
