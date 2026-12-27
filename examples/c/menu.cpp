// A game's menu for two players with gamepads, in C++: what a game or engine does with Ruin from its first frame to its
// last, with no window, files, clock or GPU of its own. The page comes from memory, the host's renderer (backend.h) draws
// each frame, and each is compared with Ruin's own. On the way both players move about and type, one's gamepad is pulled
// out and put back, the game is paused, the picture changes size, and the GPU is lost.
//
// Build it as main.c says, with a C++ compiler, or with the CMake file that comes with the integration kit
// (docs/consoles.md). It prints each step and exits with 0 when all of them held.

#include "backend.h"
#ifdef RUIN_KIT
#include "ruin_kit.h" // the integration kit has it
#endif

#include <string>
#include <vector>

namespace {

const char PAGE[] =
    "<!doctype html><html><head><link rel=\"stylesheet\" href=\"menu.css\"></head><body>"
    "<h1>Lantern Bay</h1>"
    "<section id=\"one\" player=\"1\"><h2>Player 1</h2>"
    "<button id=\"play\">Play</button><button id=\"options\">Options</button><p id=\"said\">Pick one</p></section>"
    "<section id=\"two\" player=\"2\"><h2>Player 2</h2>"
    "<input id=\"name\"><button id=\"ready\">Ready</button><p id=\"state\">Not ready</p></section>"
    "<div id=\"glow\"></div>"
    "</body></html>";

const char STYLE[] =
    "body { margin: 0; background: #141a26; color: #e8ecf4; font: 16px sans-serif; }"
    "h1 { margin: 0; padding: 16px 20px; font-size: 20px; }"
    "section { position: absolute; top: 64px; width: 180px; height: 150px; padding: 10px; overflow: hidden;"
    "          background: #202a3c; border-radius: 10px; opacity: 0.95; }"
    "#one { left: 16px; } #two { left: 224px; }"
    "h2 { margin: 0 0 8px; font-size: 15px; color: #9fb4d8; }"
    "button, input { display: block; width: 150px; height: 28px; margin: 0 0 8px; border: 2px solid #3a4c6c;"
    "                border-radius: 6px; background: #2a374f; color: #ffffff; font: 15px sans-serif; }"
    "button:focus, input:focus { border-color: #ffb454; background: #3b4a66; outline: none; }"
    "p { margin: 0; }"
    "#glow { position: absolute; left: 16px; top: 246px; height: 6px; width: 40px; background: #ffb454;"
    "        animation: glow 2s linear infinite alternate; }"
    "@keyframes glow { from { opacity: 0.2; } to { opacity: 1; } }";

// Buttons of the standard gamepad: the bottom face button, and the d-pad.
const uint32_t CONFIRM = 0, UP = 12, DOWN = 13;

struct Menu {
    RuinDocument *doc = nullptr;
    RuinCore *core = nullptr;
    uint32_t width = 424, height = 264;
    float scale = 1.0f;
    double time = 0.0;
    size_t bytes = 0; // copied into the backend's buffers for the last frame

    RuinNode node(const char *id) {
        RuinNode n = ruin_document_element(doc, id, RUIN_NUL);
        check(n != RUIN_NO_NODE, id);
        return n;
    }

    bool focused(uint32_t user, const char *id) { return ruin_document_focused(doc, user) == node(id); }

    // A press and release of a gamepad's button, as the player who has it.
    RuinResponse press(uint32_t user, uint32_t button) {
        check_status(ruin_document_set_input_user(doc, user), "say who plays");
        RuinResponse down = ruin_document_pad_button(doc, button, true);
        RuinResponse up = ruin_document_pad_button(doc, button, false);
        return up.outcome == RUIN_OUTCOME_IGNORED ? down : up;
    }

    void say(const char *id, const char *text) {
        check_status(ruin_document_set_text(doc, node(id), text, RUIN_NUL), "change a text");
    }

    // One frame: the page is brought up to date, the host's renderer draws it, and Ruin's own says the same.
    RuinDamage frame(const char *what) {
        check_status(ruin_document_set_time(doc, time), "set the clock");
        RuinDamage damage = ruin_document_update(doc, width, height, scale);
        check(damage != RUIN_DAMAGE_ERROR, what);
        check_status(ruin_core_update(core, doc), "update the core");
        backend_frame(core, &bytes);

        RuinImage ours = {0, 0, nullptr, 0};
        check_status(ruin_document_render_cpu(doc, &ours), "draw the reference");
        check(ours.width == screen.width && ours.height == screen.height, "the frames are the same size");
        unsigned off = 0;
        for (size_t i = 0; i < ours.len; i++) {
            const uint8_t alpha = ours.pixels[i | 3];
            const int want = (i & 3) == 3 ? alpha : (ours.pixels[i] * alpha + 127) / 255;
            off += abs(want - (int)screen.rgba[i]) > 3;
        }
        const size_t len = ours.len;
        ruin_image_free(&ours);
        if (off > len / 500) {
            fprintf(stderr, "FAILED: %s: %u of %u values differ from Ruin's own drawing\n", what, off, (unsigned)len);
            exit(1);
        }
        printf("%-34s %6u bytes uploaded\n", what, (unsigned)bytes);
        return damage;
    }

    std::vector<uint8_t> pixels() const {
        return std::vector<uint8_t>(screen.rgba, screen.rgba + (size_t)screen.width * screen.height * 4);
    }

    std::string text(const char *id) {
        RuinStr value = ruin_document_value(doc, node(id));
        return std::string(value.ptr ? value.ptr : "", value.len);
    }
};

} // namespace

int main() {
    if (ruin_abi_version() != RUIN_ABI_VERSION) {
        fprintf(stderr, "FAILED: ruin.h is ABI %u, the library %u\n", RUIN_ABI_VERSION, ruin_abi_version());
        return 1;
    }
#ifdef RUIN_KIT
    if (const char *why = ruin_kit_check()) {
        fprintf(stderr, "FAILED: %s\n", why);
        return 1;
    }
#endif
    Menu menu;
    menu.doc = ruin_document_from_html(PAGE, RUIN_NUL);
    check(menu.doc != nullptr, "open the page");
    RuinStr name;
    while (uint32_t kind = ruin_document_wanted_file(menu.doc, &name)) {
        check(kind == RUIN_FILE_STYLESHEET && strcmp(name.ptr, "menu.css") == 0, "the page wants only its style sheet");
        check_status(ruin_document_load_file(menu.doc, kind, name.ptr, name.len, (const uint8_t *)STYLE, sizeof STYLE - 1),
                     "hand over the style sheet");
    }
    check(ruin_document_diagnostics(menu.doc).len == 0, "the page has no problems");
    check_status(ruin_document_set_player_input(menu.doc, RUIN_PLAYER_INPUT_OWNER), "keep the players apart");
    menu.core = ruin_core_new(8192);
    check(menu.core != nullptr, "make the core");
    check(menu.frame("the first frame") == RUIN_DAMAGE_FULL, "the first frame is a whole one");

    // Player 1 moves with the d-pad and picks. What that does is the game's.
    check(ruin_document_focus(menu.doc, 1, menu.node("play")), "player 1 starts at Play");
    check(ruin_document_focus(menu.doc, 2, menu.node("name")), "player 2 starts at the name");
    menu.press(1, DOWN);
    check(menu.focused(1, "options") && menu.focused(2, "name"), "the d-pad moves its own player");
    menu.frame("player 1 moves down");
    RuinResponse picked = menu.press(1, CONFIRM);
    check(picked.outcome == RUIN_OUTCOME_ACTIVATED && picked.node == menu.node("options"), "player 1 picks Options");
    menu.say("said", "Options it is");
    menu.frame("player 1 picks Options");

    // Player 2 types: what the console's keyboard gives, the game passes on.
    check_status(ruin_document_set_input_user(menu.doc, 2), "player 2 plays");
    check(ruin_document_text(menu.doc, "Mira", RUIN_NUL).outcome == RUIN_OUTCOME_EDITED, "player 2 types");
    check(menu.text("name") == "Mira", "the name is typed");
    menu.frame("player 2 types a name");

    // Their gamepad goes, with a button held: the game lets go of it for them, and nothing is pressed.
    ruin_document_focus(menu.doc, 2, menu.node("ready"));
    ruin_document_pad_button(menu.doc, CONFIRM, true);
    check(ruin_document_blur(menu.doc).outcome != RUIN_OUTCOME_ACTIVATED, "a lost gamepad presses nothing");
    check_status(ruin_document_set_pad(menu.doc, 2, RUIN_PAD_NONE), "player 2's gamepad goes");
    check(ruin_document_playing_with(menu.doc, 2) == RUIN_PAD_NONE, "player 2 has no gamepad");
    menu.press(1, UP);
    check(menu.focused(1, "play"), "player 1 plays on");
    menu.frame("player 2's gamepad goes");
    check_status(ruin_document_set_pad(menu.doc, 2, RUIN_PAD_GENERIC), "it comes back");
    if (!menu.focused(2, "ready")) {
        check(ruin_document_focus(menu.doc, 2, menu.node("ready")), "player 2 is back at Ready");
    }
    picked = menu.press(2, CONFIRM);
    check(picked.outcome == RUIN_OUTCOME_ACTIVATED && picked.node == menu.node("ready"), "player 2 is ready");
    menu.say("state", "Ready");
    menu.frame("player 2 comes back");

    // Paused: the game stops the clock, and there's nothing to draw. Then it goes on from where it was.
    const std::vector<uint8_t> before = menu.pixels();
    for (int i = 0; i < 3; i++) {
        menu.frame("paused");
        check(menu.bytes == 0, "a frame where nothing changed uploads nothing");
        check(menu.pixels() == before, "a paused frame stays as it was");
    }
    menu.time += 0.75;
    menu.frame("resumed");
    check(menu.pixels() != before, "the animation goes on");

    // Another size, as when a console is put in its dock.
    menu.width *= 2;
    menu.height *= 2;
    menu.scale = 2.0f;
    menu.frame("twice the size");

    // The GPU is lost, with all that was on it. The page isn't: a new core draws it again whole.
    const std::vector<uint8_t> last = menu.pixels();
    ruin_core_free(menu.core);
    backend_drop();
    menu.core = ruin_core_new(8192);
    check(menu.core != nullptr, "make another core");
    menu.frame("the GPU came back");
    check(menu.pixels() == last, "the page is as it was");
    check(menu.text("name") == "Mira", "the name is still there");
    menu.press(1, DOWN);
    check(menu.focused(1, "options") && menu.focused(2, "ready"), "both players are where they were");
    menu.frame("and the players go on");

    ruin_core_free(menu.core);
    ruin_document_free(menu.doc);
    backend_drop();
    printf("ok: the menu works, and every frame is as Ruin draws it itself\n");
    return 0;
}
