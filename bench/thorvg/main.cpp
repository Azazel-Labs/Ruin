// Completed frames through ThorVG's CPU (software) engine. Timings are cloud-only.
//
// ThorVG draws vector scenes and has no layout or controls, so this places every shape and line of text where the
// Rust harness's page puts them, and changes them as its scenes do. Lottie spinners are ThorVG's own ground: there it
// plays the same spinner.json that Ruin does.
#include <thorvg.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>

static void require(bool ok, const std::string& message) {
    if (!ok) throw std::runtime_error(message);
}
static void check(tvg::Result result, const std::string& what) {
    require(result == tvg::Result::Success, what + " failed (ThorVG result " + std::to_string(int(result)) + ")");
}
using Clock = std::chrono::steady_clock;
static double percentile(std::vector<double> v, double p) {
    std::sort(v.begin(), v.end());
    return v[std::min(v.size() - 1, size_t(std::ceil(p * v.size())) - 1)];
}
static std::string label(int i, int frame = -1) {
    char text[32];
    if (frame < 0) std::snprintf(text, sizeof(text), "Item %03d", i);
    else std::snprintf(text, sizeof(text), "%06d", (i * 7919 + frame * 104729) % 1000000);
    return text;
}
static std::string slurp(const std::filesystem::path& path) {
    std::ifstream in(path, std::ios::binary);
    require(bool(in), "can't read " + path.string());
    return {std::istreambuf_iterator<char>(in), std::istreambuf_iterator<char>()};
}

// The page, in logical pixels (bench/src/rendered/app.rs, and bench/src/scenes.rs for the spinners).
constexpr int COUNT = 128, COLS = 8, ROWS = 10000, POOL = 24;
constexpr float HEIGHT = 720, PAD = 16, GAP = 6, BUTTON = 30, LIST = 660, ROW = 30, FONT_PX = 14;
constexpr int SPINNERS = 100, SPINNER_COLUMNS = 10;
constexpr float SPINNER = 48, SPINNER_GAP = 8;
// ThorVG takes a font size in points and draws it at 96/72 pixels a point.
constexpr float FONT_PT = FONT_PX * 72.f / 96.f;
struct Rgb { uint8_t r, g, b; };
constexpr Rgb BG{244, 245, 247}, TEXT{28, 32, 48}, BUTTON_BG{255, 255, 255}, HOVER{220, 230, 250}, BORDER{221, 224, 232},
    SPIN{92, 92, 214};

static float cell(float width) { return (width - 2 * PAD - GAP * (COLS - 1)) / COLS; }
static void spinner_center(int k, float& x, float& y) {
    const float step = SPINNER + SPINNER_GAP;
    x = SPINNER_GAP + (k % SPINNER_COLUMNS) * step + SPINNER / 2;
    y = SPINNER_GAP + (k / SPINNER_COLUMNS) * step + SPINNER / 2;
}
static tvg::Text* text(const std::string& value, float w, float h, float align_x) {
    auto* t = tvg::Text::gen();
    check(t->font("Inter"), "font");
    check(t->size(FONT_PT), "font size");
    check(t->text(value.c_str()), "text");
    check(t->fill(TEXT.r, TEXT.g, TEXT.b), "text color");
    check(t->layout(w, h), "text box");
    check(t->align(align_x, 0.5f), "text alignment");
    return t;
}
// A button's box: its 1px border is inside it, as with box-sizing: border-box, so the stroke runs half a pixel in.
static void button_shape(tvg::Shape* shape, float w) {
    check(shape->reset(), "reset");
    check(shape->appendRect(0.5f, 0.5f, w - 1, BUTTON - 1, 3.5f, 3.5f), "button box");
}

struct Pixels {
    std::vector<uint32_t> data;
    uint32_t stride, width, height;
    uint32_t at(float x, float y, float scale) const {
        return data[size_t(y * scale) * stride + size_t(x * scale)];
    }
};
static bool near(uint32_t argb, Rgb c, int tolerance = 2) {
    const int r = (argb >> 16) & 255, g = (argb >> 8) & 255, b = argb & 255;
    return std::abs(r - c.r) <= tolerance && std::abs(g - c.g) <= tolerance && std::abs(b - c.b) <= tolerance;
}
static std::string hex(uint32_t argb) {
    char text[16];
    std::snprintf(text, sizeof(text), "#%06x", argb & 0xffffff);
    return text;
}
static void write_bmp(const std::filesystem::path& path, const Pixels& p);
static void capture(const std::filesystem::path& path, const Pixels& p) {
    size_t changed = 0;
    for (uint32_t y = 0; y < p.height; ++y) for (uint32_t x = 0; x < p.width; ++x) {
        const uint32_t pixel = p.data[size_t(y) * p.stride + x];
        require(pixel >> 24 == 255, "nonopaque output");
        changed += (pixel & 0xffffff) != (p.data[0] & 0xffffff);
    }
    require(changed > 100, "blank capture");
    write_bmp(path, p);
}
static void write_bmp(const std::filesystem::path& path, const Pixels& p) {
    std::ofstream out(path, std::ios::binary);
    const unsigned stride = (p.width * 3 + 3) & ~3u;
    unsigned char header[54] = {};
    const auto word = [&](int offset, unsigned value) {
        for (int i = 0; i < 4; ++i) header[offset + i] = static_cast<unsigned char>(value >> (8 * i));
    };
    header[0] = 'B'; header[1] = 'M';
    word(2, 54 + stride * p.height); word(10, 54); word(14, 40);
    word(18, p.width); word(22, p.height);
    header[26] = 1; header[28] = 24; word(34, stride * p.height);
    out.write(reinterpret_cast<const char*>(header), sizeof(header));
    std::vector<unsigned char> row(stride);
    for (int y = int(p.height) - 1; y >= 0; --y) {
        for (uint32_t x = 0; x < p.width; ++x) {
            const uint32_t pixel = p.data[size_t(y) * p.stride + x];
            row[x * 3] = pixel & 255; row[x * 3 + 1] = (pixel >> 8) & 255; row[x * 3 + 2] = (pixel >> 16) & 255;
        }
        out.write(reinterpret_cast<const char*>(row.data()), row.size());
    }
    require(bool(out), "write capture failed");
}

int main(int argc, char** argv) try {
    bool smoke = false, local = false, partial = true;
    float scale = 1;
    int frames = 120;
    unsigned threads = std::max(1u, std::thread::hardware_concurrency()) - 1;
    std::string font, spinner, only;
    std::filesystem::path output = "thorvg-results";
    for (int i = 1; i < argc; ++i) {
        const std::string arg = argv[i];
        if (arg == "--smoke") smoke = true;
        // Timings on this machine, asked for by whoever runs bench/local.py on it.
        else if (arg == "--local") local = true;
        else if (arg == "--full-redraw") partial = false;
        else {
            require(i + 1 < argc, "missing option value");
            const std::string value = argv[++i];
            if (arg == "--font") font = value;
            else if (arg == "--spinner") spinner = value;
            else if (arg == "--out") output = value;
            else if (arg == "--scale") scale = std::stof(value);
            else if (arg == "--scene") only = value;
            else if (arg == "--frames") frames = std::stoi(value);
            else if (arg == "--threads") threads = unsigned(std::stoul(value));
            else throw std::runtime_error("unknown option " + arg);
        }
    }
    require(smoke || local || std::getenv("CI"), "timings run in cloud CI or through bench/local.py; use --smoke otherwise");
    require(scale == 1 || scale == 1.5f || scale == 2, "scale must be 1, 1.5, or 2");
    require(frames > 0 && frames < 10000 && !font.empty() && !spinner.empty(),
        "positive --frames, --font and --spinner required");
    const int warmup = smoke ? 4 : 30;
    if (smoke) frames = 4;
    check(tvg::Initializer::init(threads), "ThorVG initialization");
    const std::string font_data = slurp(font), spinner_json = slurp(spinner);
    check(tvg::Text::load("Inter", font_data.data(), uint32_t(font_data.size()), "ttf", true), "Inter font");

    std::filesystem::create_directories(output);
    {
        std::ofstream environment(output / "environment.txt");
        environment << "ThorVG 1.1.4 (v1.1.4)\nrenderer: ThorVG CPU engine (SwCanvas)\ndevice type: Cpu\n"
            << "worker threads: " << threads << " of " << std::thread::hardware_concurrency() << " hardware threads\n"
            << "partial rendering (EngineOption::SmartRender): " << (partial ? "on" : "off") << "\nscale: " << scale
            << "\nARGB8888 target; text drawn as outlines from Inter Variable; Lottie through ThorVG's own loader\n"
            << "completion: Canvas::sync included; capture excluded; allocations not instrumented\n";
    }
    std::cout << "ThorVG 1.1.4 CPU, " << threads << " worker threads, partial rendering " << (partial ? "on" : "off")
        << '\n';

    std::ofstream report, json;
    if (!smoke) {
        report.open(output / "results.md"); json.open(output / "results.json");
        report << "| Scene | Backend | Update us | Render us | Complete us | p99 us | Completed |\n"
            << "|---|---|---:|---:|---:|---:|---:|\n";
        json << "[\n";
    }
    bool first = true, found = false;
    for (const std::string scene : {"idle", "redraw", "hover", "counter", "column", "numbers", "scroll", "resize", "spinners"}) {
        if (!only.empty() && only != scene) continue;
        found = true;
        Pixels pixels{std::vector<uint32_t>(size_t(1280 * scale) * size_t(HEIGHT * scale)), uint32_t(1280 * scale),
            uint32_t(1280 * scale), uint32_t(HEIGHT * scale)};
        auto* canvas = tvg::SwCanvas::gen(partial ? tvg::EngineOption::SmartRender : tvg::EngineOption::Default);
        require(canvas != nullptr, "canvas");
        check(canvas->target(pixels.data.data(), pixels.stride, pixels.width, pixels.height,
            tvg::ColorSpace::ARGB8888), "target");
        // Everything in one scene scaled to device pixels: the background, then the page.
        auto* root = tvg::Scene::gen();
        check(root->scale(scale), "scale");
        auto* background = tvg::Shape::gen();
        check(background->appendRect(0, 0, 1280, HEIGHT), "background");
        check(background->fill(BG.r, BG.g, BG.b), "background color");
        check(root->add(background), "add");
        std::vector<tvg::Shape*> boxes;
        std::vector<tvg::Text*> labels;
        std::vector<tvg::Animation*> spinners;
        tvg::Scene* rows = nullptr;
        if (scene == "scroll") {
            // The list's 24 pooled rows, clipped to its box, moved and relabeled as it scrolls.
            rows = tvg::Scene::gen();
            auto* clip = tvg::Shape::gen();
            check(clip->appendRect(PAD, PAD, 1280 - 2 * PAD, LIST), "list clip");
            check(rows->clip(clip), "clip");
            for (int i = 0; i < POOL; ++i) {
                labels.push_back(text("Row", 1280 - 2 * PAD, ROW, 0));
                check(rows->add(labels.back()), "add");
            }
            check(root->add(rows), "add");
        } else if (scene == "spinners") {
            for (int k = 0; k < SPINNERS; ++k) {
                auto* animation = tvg::Animation::gen();
                auto* picture = animation->picture();
                // Copied: the Lottie parser reads its JSON in place.
                check(picture->load(spinner_json.data(), uint32_t(spinner_json.size()), "lottie+json", nullptr, true),
                    "spinner.json");
                float x, y;
                spinner_center(k, x, y);
                check(picture->size(SPINNER, SPINNER), "spinner size");
                check(picture->translate(x - SPINNER / 2, y - SPINNER / 2), "spinner position");
                check(root->add(picture), "add");
                spinners.push_back(animation);
            }
            require(std::abs(spinners[0]->totalFrame() - 60) < 0.5f, "the spinner is a 60-frame animation");
        } else {
            for (int i = 0; i < COUNT; ++i) {
                boxes.push_back(tvg::Shape::gen());
                check(boxes.back()->fill(BUTTON_BG.r, BUTTON_BG.g, BUTTON_BG.b), "button color");
                check(boxes.back()->strokeWidth(1), "border width");
                check(boxes.back()->strokeFill(BORDER.r, BORDER.g, BORDER.b), "border color");
                labels.push_back(text(label(i), 1, BUTTON, 0.5f));
                check(root->add(boxes.back()), "add");
                check(root->add(labels.back()), "add");
            }
        }
        check(canvas->add(root), "add");

        std::vector<double> updates, renders, totals;
        // One label, the first column or the whole grid, as in rendered/app.rs.
        const int end_label = scene == "counter" ? 1 : scene == "column" || scene == "numbers" ? COUNT : 0;
        const int step = scene == "column" ? COLS : 1;
        int completed = 0, previous_row = -1, hovered = -1;
        float width = 1280;
        for (int frame = 0; frame < warmup + frames; ++frame) {
            Clock::time_point start{}, updated{}, end{};
            if (!smoke) start = Clock::now();
            const bool draw = scene != "idle" || frame == 0;
            if (draw) {
                const float was = width;
                width = scene == "resize" && frame % 2 == 0 ? 960 : 1280;
                if (width != was) {
                    pixels.width = uint32_t(width * scale);
                    check(canvas->target(pixels.data.data(), pixels.stride, pixels.width, pixels.height,
                        tvg::ColorSpace::ARGB8888), "target");
                }
                if (scene == "scroll") {
                    const int offset = frame * 17 % 200000, row = offset / int(ROW);
                    for (int i = 0; i < POOL; ++i) {
                        check(labels[i]->translate(PAD, PAD + (row + i) * ROW - offset), "row position");
                        if (row != previous_row) {
                            char value[32];
                            std::snprintf(value, sizeof(value), "Row %05d", std::min(row + i, ROWS - 1));
                            check(labels[i]->text(value), "row text");
                        }
                    }
                    previous_row = row;
                } else if (scene == "spinners") {
                    // A second turn at 60 frames a second; frame() says so when the frame hasn't changed.
                    const float at = float(frame % 60);
                    for (auto* animation : spinners) {
                        const auto result = animation->frame(at);
                        require(result == tvg::Result::Success || result == tvg::Result::InsufficientCondition,
                            "spinner frame");
                    }
                } else {
                    const float w = cell(width);
                    for (int i = 0; i < COUNT; ++i) {
                        if (frame == 0 || width != was) {
                            const float x = PAD + (i % COLS) * (w + GAP), y = PAD + (i / COLS) * (BUTTON + GAP);
                            button_shape(boxes[i], w);
                            check(boxes[i]->translate(x, y), "button position");
                            check(labels[i]->layout(w, BUTTON), "label box");
                            check(labels[i]->translate(x, y), "label position");
                        }
                    }
                    for (int i = 0; i < end_label; i += step) check(labels[i]->text(label(i, frame).c_str()), "number");
                    if (scene == "hover" && frame > 0) {
                        if (hovered >= 0) check(boxes[hovered]->fill(BUTTON_BG.r, BUTTON_BG.g, BUTTON_BG.b), "unhover");
                        hovered = frame % COUNT;
                        check(boxes[hovered]->fill(HOVER.r, HOVER.g, HOVER.b), "hover");
                    }
                }
                check(canvas->update(), "update");
                if (!smoke) updated = Clock::now();
                const auto drawn = canvas->draw(false);
                // With nothing changed, there's nothing to draw.
                require(drawn == tvg::Result::Success || drawn == tvg::Result::InsufficientCondition, "draw");
                const auto synced = canvas->sync();
                require(synced == tvg::Result::Success || synced == tvg::Result::InsufficientCondition, "sync");
            } else if (!smoke) updated = Clock::now();
            if (!smoke) end = Clock::now();
            if (smoke) try {
                // What's on screen is what the page has: no skipped work shows up as a speedup.
                const auto expect = [&](float x, float y, Rgb color, const std::string& what) {
                    const uint32_t got = pixels.at(x, y, scale);
                    require(near(got, color), what + " at " + std::to_string(x) + "," + std::to_string(y) + " is " +
                        hex(got) + " in frame " + std::to_string(frame));
                };
                expect(width - 4, HEIGHT - 4, BG, "background");
                if (scene == "spinners") for (int k = 0; k < SPINNERS; ++k) {
                    float x, y;
                    spinner_center(k, x, y);
                    expect(x, y, SPIN, "spinner dot");
                    expect(x - SPINNER / 2 + 1, y - SPINNER / 2 + 1, BG, "spinner corner");
                } else if (scene == "scroll") {
                    // The rows whose middles are in the list, where this frame's scroll puts them.
                    const int offset = frame * 17 % 200000, first = offset / int(ROW) + 1;
                    int lines = 0;
                    for (int row = first; row < first + 21; ++row) {
                        const float y = PAD + row * ROW - offset + ROW / 2;
                        bool ink = false;
                        for (float x = PAD; x < PAD + 80 && !ink; x += 1.f / scale) ink = !near(pixels.at(x, y, scale), BG, 8);
                        lines += ink;
                    }
                    require(lines >= 20, "virtual list rows drawn: " + std::to_string(lines));
                    expect(PAD + 200, PAD + first * ROW - offset + ROW / 2, BG, "row past its text");
                    expect(PAD / 2, PAD + 100, BG, "outside the list");
                } else for (int i = 0; i < COUNT; ++i) {
                    const bool changes = scene == "numbers" || (scene == "counter" && i == 0) || (scene == "column" && i % COLS == 0);
                    require(labels[i]->text() == label(i, changes ? frame : -1), "button label");
                    const float w = cell(width), x = PAD + (i % COLS) * (w + GAP), y = PAD + (i / COLS) * (BUTTON + GAP);
                    expect(x + 3, y + BUTTON / 2, i == hovered ? HOVER : BUTTON_BG, "button " + std::to_string(i));
                    expect(x + w / 2, y + 0.5f, BORDER, "button border " + std::to_string(i));
                    expect(x + w + GAP / 2, y + BUTTON / 2, BG, "gap after button " + std::to_string(i));
                    bool ink = false;
                    for (float lx = x + w / 2 - 20; lx < x + w / 2 + 20 && !ink; lx += 1.f / scale)
                        ink = near(pixels.at(lx, y + BUTTON / 2, scale), TEXT, 40);
                    require(ink, "button " + std::to_string(i) + "'s label");
                }
            } catch (...) {
                // The frame that failed, to see why.
                write_bmp(output / (scene + "-failed.bmp"), pixels);
                throw;
            }
            if (frame >= warmup) {
                completed += draw;
                if (!smoke) {
                    updates.push_back(std::chrono::duration<double, std::micro>(updated - start).count());
                    renders.push_back(std::chrono::duration<double, std::micro>(end - updated).count());
                    totals.push_back(std::chrono::duration<double, std::micro>(end - start).count());
                }
            }
        }
        capture(output / (scene + ".bmp"), pixels);
        if (smoke) std::cout << scene << ": pixels checked; no timing\n";
        else {
            const double u = percentile(updates, .5), r = percentile(renders, .5), t = percentile(totals, .5),
                p = percentile(totals, .99);
            report << "| " << scene << " | thorvg-sw | " << u << " | " << r << " | " << t << " | " << p << " | "
                << completed << '/' << frames << " |\n";
            if (!first) json << ",\n";
            first = false;
            json << "{\"scene\":\"" << scene << "\",\"backend\":\"thorvg-sw\",\"update_us\":" << u << ",\"render_us\":"
                << r << ",\"complete_us\":" << t << ",\"p99_us\":" << p << ",\"completed\":" << completed
                << ",\"frames\":" << frames << '}';
        }
        for (auto* animation : spinners) delete animation;
        delete canvas;
    }
    require(found, "unknown scene");
    if (!smoke) json << "\n]\n";
    check(tvg::Initializer::term(), "ThorVG shutdown");
    return 0;
} catch (const std::exception& e) { std::cerr << e.what() << '\n'; return 1; }
