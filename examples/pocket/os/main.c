// The Pocket's half of the menu: passes on the buttons, and gives Ruin the picture that's next on the screen to draw in.
#include <string.h>

#include "of.h"
#include "ruin.h"

#define PIXELS (OF_SCREEN_W * OF_SCREEN_H)
#define PICTURES 3

// openfpgaOS takes turns with three pictures, and gives each by its address: this is its number.
static uint32_t which(const uint16_t *picture) {
  static const uint16_t *s_seen[PICTURES];
  uint32_t i = 0;
  while (i < PICTURES - 1 && s_seen[i] && s_seen[i] != picture) {
    i++;
  }
  s_seen[i] = picture;
  return i;
}

// `play` and a script, as in tests/film.txt, plays that and ends.
int main(int argc, char **argv) {
  of_video_init();
  of_video_set_color_mode(OF_VIDEO_MODE_RGB565);
  of_video_set_display_mode(OF_DISPLAY_FRAMEBUFFER);
  Ruin_t *ruin = ruin_new();
  bool scripted = argc > 2 && !strcmp(argv[1], "play");
  if (scripted) {
    ruin_script(ruin, argv[2]);
  }
  for (;;) {
    of_input_poll();
    uint32_t start = of_time_us();
    if (!scripted) {
      of_input_state_t pad;
      uint32_t held = of_input_state(0, &pad);
      ruin_frame(ruin, held, pad.buttons_pressed);
    } else if (!ruin_play(ruin)) {
      return 0;
    }
    uint16_t *picture = of_video_surface16();
    ruin_draw(ruin, (slice_mut_uint16_t){picture, PIXELS}, which(picture));
    ruin_took(ruin, of_time_us() - start);
    // Even when nothing changed, as that's what waits for the screen.
    of_video_flip();
    of_video_wait_flip();
  }
}
