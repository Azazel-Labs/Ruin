// The panel as a part for Wokwi's simulator: an 800 by 480 sheet of electronic paper with a UC8179 controller. It does what
// ../../panel does in Rust, more simply, so that the program for the chip can run against it. Whatever the real panel
// wouldn't take turns it red, and says why.
//
// wokwi.py compiles it, with clang and wasm-ld and no C library.
#include <stdbool.h>
#include <stdint.h>

#define IMPORT(name) extern __attribute__((import_module("env"), import_name(name)))
#define EXPORT(name) __attribute__((export_name(name)))

// What it uses of Wokwi's interface for parts (https://docs.wokwi.com/chips-api/getting-started).
enum { LOW, HIGH };
enum { INPUT = 0, INPUT_PULLUP = 2, OUTPUT_HIGH = 17 };
enum { RISING = 1, FALLING, BOTH };
typedef struct {
    void *user;
    uint32_t edge;
    void (*change)(void *user, int32_t pin, uint32_t value);
} watch_t;
typedef struct {
    void *user;
    int32_t sck, mosi, miso;
    uint32_t mode;
    void (*done)(void *user, uint8_t *bytes, uint32_t count);
    uint32_t reserved[8];
} spi_t;
typedef struct {
    void *user;
    void (*callback)(void *user);
    uint32_t reserved[8];
} timer_t;
IMPORT("pinInit") int32_t pin_init(const char *name, uint32_t mode);
IMPORT("pinRead") uint32_t pin_read(int32_t pin);
IMPORT("pinWrite") void pin_write(int32_t pin, uint32_t value);
IMPORT("pinWatch") bool pin_watch(int32_t pin, const watch_t *watch);
IMPORT("spiInit") uint32_t spi_init(const spi_t *spi);
IMPORT("spiStart") void spi_start(uint32_t spi, uint8_t *bytes, uint32_t count);
IMPORT("spiStop") void spi_stop(uint32_t spi);
IMPORT("timerInit") uint32_t timer_init(const timer_t *timer);
IMPORT("timerStart") void timer_start(uint32_t timer, uint32_t micros, bool repeat);
IMPORT("framebufferInit") uint32_t framebuffer_init(uint32_t *width, uint32_t *height);
IMPORT("bufferRead") void buffer_read(uint32_t buffer, uint32_t at, void *bytes, uint32_t count);
IMPORT("bufferWrite") void buffer_write(uint32_t buffer, uint32_t at, const void *bytes, uint32_t count);
typedef struct {
    const char *text;
    uint32_t length;
} piece_t;
extern __attribute__((import_module("wasi_snapshot_preview1"), import_name("fd_write"))) int32_t
fd_write(int32_t file, const piece_t *pieces, int32_t count, uint32_t *written);

EXPORT("__wokwi_api_version_1") int version(void) { return 1; }

enum { W = 800, H = 480, ROW = W / 8 };
// Black and white as the ink really looks: red, green and blue.
static const uint8_t INK[2][3] = {{44, 44, 47}, {229, 228, 221}};
// Of 100, how much of what a dot was is left after a quick refresh.
enum { GHOST = 8 };

static int32_t cs, dc, rst, busy;
static uint32_t spi, timer, screen;
static uint8_t incoming[1024];
// The picture it shows and the one it's to show, 1 for white, and how much of each has come.
static uint8_t pictures[2][ROW * H];
static uint32_t come[2];
static uint8_t data[16];
static uint32_t count;
static uint8_t command;
static bool is_data, is_asleep, is_on, is_set_up, is_busy, is_broken;
static bool is_quick[2], is_windowed, is_refreshing;
// Left, top, right and bottom.
static uint32_t window[4];

static void all(uint8_t r, uint8_t g, uint8_t b) {
    uint8_t row[W * 4];
    for (int x = 0; x < W; x++) {
        row[x * 4] = r, row[x * 4 + 1] = g, row[x * 4 + 2] = b, row[x * 4 + 3] = 255;
    }
    for (int y = 0; y < H; y++) buffer_write(screen, y * W * 4, row, sizeof row);
}

static void broken(const char *why) {
    if (is_broken) return;
    is_broken = true;
    uint32_t n = 0, written;
    while (why[n]) n++;
    const piece_t pieces[] = {{"The panel: ", 11}, {why, n}, {"\n", 1}};
    fd_write(1, pieces, 3, &written);
    all(255, 0, 0);
}

static void wait(uint32_t micros) {
    is_busy = true;
    pin_write(busy, LOW);
    timer_start(timer, micros, false);
}

static bool dot(int picture, uint32_t x, uint32_t y) {
    return pictures[picture][y * ROW + x / 8] & 0x80 >> x % 8;
}

static void refresh(void) {
    if (!is_on || !is_set_up) return broken("a refresh before it's set up and its power on");
    uint32_t whole = (window[2] - window[0]) / 8 * (window[3] - window[1]);
    if (come[0] != whole || come[1] != whole) return broken("a refresh with part of a picture missing");
    bool quick = is_quick[0] && is_quick[1];
    if (!quick && is_windowed) return broken("a full refresh of only a part");
    is_refreshing = true;
    // The flash of a full one is only a black one here.
    if (!quick) all(INK[0][0], INK[0][1], INK[0][2]);
    wait(quick ? 430000 : 3500000);
}

// It's done with what kept it busy.
static void done(void *user) {
    (void)user;
    if (is_broken) return;
    is_busy = false;
    pin_write(busy, HIGH);
    if (!is_refreshing) return;
    is_refreshing = false;
    bool quick = is_quick[0] && is_quick[1];
    uint8_t row[W * 4];
    for (uint32_t y = window[1]; y < window[3]; y++) {
        buffer_read(screen, y * W * 4, row, sizeof row);
        for (uint32_t x = window[0]; x < window[2]; x++) {
            bool to = dot(1, x, y);
            if (quick && dot(0, x, y) == to) continue;
            for (int c = 0; c < 3; c++) {
                int ink = INK[to][c], was = row[x * 4 + c];
                row[x * 4 + c] = quick ? ink + (was - ink) * GHOST / 100 : ink;
            }
        }
        buffer_write(screen, y * W * 4, row, sizeof row);
    }
}

static void begin(uint8_t c) {
    if (is_asleep) return broken("a command in deep sleep, which only a reset ends");
    if (is_busy) return broken("a command while it's busy");
    command = c;
    count = 0;
    switch (c) {
    case 0x00: case 0x01: case 0x06: case 0x07: case 0x50: case 0x60: case 0x61: case 0x90: case 0xe0: case 0xe5:
        return;
    case 0x02: is_on = false; return wait(40000);
    case 0x04: is_on = true; return wait(130000);
    case 0x10: come[0] = 0; return;
    case 0x13: come[1] = 0; return;
    case 0x12: return refresh();
    case 0x91: is_windowed = true; return;
    default: return broken("a command it doesn't know");
    }
}

static void take(uint8_t byte) {
    if (is_asleep) return broken("data in deep sleep");
    if (command == 0x10 || command == 0x13) {
        int which = command == 0x13;
        uint32_t wide = (window[2] - window[0]) / 8, at = come[which]++;
        if (at >= wide * (window[3] - window[1])) return broken("more of a picture than its window has room for");
        pictures[which][(window[1] + at / wide) * ROW + window[0] / 8 + at % wide] = byte;
        return;
    }
    if (count == sizeof data) return broken("too much data");
    data[count++] = byte;
    if (command == 0x00 && byte != 0x1f) return broken("a panel setting that isn't black and white");
    if (command == 0x50 && count == 1 && (byte & 0x33) != 0x21) return broken("1 isn't white in both pictures");
    if (command == 0x61 && count == 4) {
        if ((data[0] << 8 | data[1]) != W || (data[2] << 8 | data[3]) != H) return broken("another size");
        is_set_up = true;
    }
    if (command == 0xe0) is_quick[0] = byte == 0x02;
    if (command == 0xe5) is_quick[1] = byte == 110;
    if (command == 0x07) {
        if (byte != 0xa5 || is_on) return broken("deep sleep without its word, or with its power on");
        is_asleep = true;
    }
    if (command == 0x90 && count == 9) {
        uint32_t v[4];
        for (int i = 0; i < 4; i++) v[i] = data[i * 2] << 8 | data[i * 2 + 1];
        if (!is_windowed || v[0] % 8 || v[1] % 8 != 7 || v[0] > v[1] || v[2] > v[3] || v[1] >= W || v[3] >= H) {
            return broken("a window that isn't whole bytes on the panel");
        }
        window[0] = v[0], window[1] = v[2], window[2] = v[1] + 1, window[3] = v[3] + 1;
    }
}

static void bytes(void *user, uint8_t *from, uint32_t n) {
    (void)user;
    for (uint32_t i = 0; i < n && !is_broken; i++) {
        if (is_data) take(from[i]);
        else begin(from[i]);
    }
    if (pin_read(cs) == LOW) spi_start(spi, incoming, sizeof incoming);
}

static void select(void *user, int32_t pin, uint32_t value) {
    (void)user, (void)pin;
    if (value == LOW) {
        is_data = pin_read(dc) == HIGH;
        spi_start(spi, incoming, sizeof incoming);
    } else {
        spi_stop(spi);
    }
}

// It wakes knowing nothing, but the ink is where it was.
static void reset(void *user, int32_t pin, uint32_t value) {
    (void)user, (void)pin, (void)value;
    is_asleep = is_on = is_set_up = is_quick[0] = is_quick[1] = is_windowed = false;
    window[0] = window[1] = 0, window[2] = W, window[3] = H;
    come[0] = come[1] = 0;
}

EXPORT("chipInit") void chip_init(void) {
    cs = pin_init("CS", INPUT_PULLUP);
    dc = pin_init("DC", INPUT);
    rst = pin_init("RST", INPUT_PULLUP);
    busy = pin_init("BUSY", OUTPUT_HIGH);
    // Each of these is read when it's given, and only then.
    static const watch_t on_select = {.edge = BOTH, .change = select}, on_reset = {.edge = FALLING, .change = reset};
    pin_watch(cs, &on_select);
    pin_watch(rst, &on_reset);
    static const timer_t on_done = {.callback = done};
    timer = timer_init(&on_done);
    static spi_t wires = {.miso = -1, .done = bytes};
    wires.sck = pin_init("SCK", INPUT), wires.mosi = pin_init("MOSI", INPUT);
    spi = spi_init(&wires);
    // The simulator may see one clock too many the first time a part listens, so that time is now, with nothing to hear.
    spi_start(spi, incoming, sizeof incoming);
    spi_stop(spi);
    uint32_t w, h;
    screen = framebuffer_init(&w, &h);
    // Whatever it showed last.
    all(150, 150, 146);
    reset(0, 0, 0);
}
