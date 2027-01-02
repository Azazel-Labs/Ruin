// Drawing alone: the scenes that ruin-bench --drawing wrote, as ThorVG draws them on the CPU. Each has its shapes,
// text, colors and places in device pixels, and what every frame changes. All of it is read, and every letter placed,
// before the clock starts. A frame's time runs from making its changes until the pixels are drawn. Timings are
// cloud-only.
#include "common.h"
#include <cstdlib>
#include <iostream>
#include <map>
#include <sstream>
#include <thread>

namespace {

struct Rgba { uint8_t r, g, b, a; };
struct Step { tvg::Paint* paint; bool moves; tvg::Matrix at; Rgba color; };

template <typename T> T next(std::istream& in) {
    T value;
    require(bool(in >> value), "the scene ends too soon");
    return value;
}
Rgba color(std::istream& in) {
    const auto v = uint32_t(std::stoul(next<std::string>(in), nullptr, 16));
    return {uint8_t(v >> 24), uint8_t(v >> 16), uint8_t(v >> 8), uint8_t(v)};
}
// From SVG's order, a b c d e f.
tvg::Matrix matrix(std::istream& in) {
    float v[6];
    for (auto& f : v) f = next<float>(in);
    return {v[0], v[2], v[4], v[1], v[3], v[5], 0, 0, 1};
}
// A line of text is placed by its baseline, and ThorVG's by its top: this much higher.
tvg::Matrix raised(tvg::Matrix m, float ascent) {
    m.e13 -= m.e12 * ascent;
    m.e23 -= m.e22 * ascent;
    return m;
}

void path(std::istream& in, tvg::Shape* shape) {
    const auto f = [&] { return next<float>(in); };
    for (auto left = next<int>(in); left > 0; --left) {
        const auto kind = next<char>(in);
        float p[6];
        for (int i = 0; i < (kind == 'C' ? 6 : kind == 'Z' ? 0 : 2); ++i) p[i] = f();
        if (kind == 'M') check(shape->moveTo(p[0], p[1]), "move");
        else if (kind == 'L') check(shape->lineTo(p[0], p[1]), "line");
        else if (kind == 'C') check(shape->cubicTo(p[0], p[1], p[2], p[3], p[4], p[5]), "curve");
        else if (kind == 'Z') check(shape->close(), "close");
        else throw std::runtime_error("unknown path command");
    }
}

// A shape's ink, as its fill or its line's.
void ink(std::istream& in, tvg::Shape* shape, bool line) {
    const auto kind = next<std::string>(in);
    if (kind == "solid") {
        const auto c = color(in);
        check(line ? shape->strokeFill(c.r, c.g, c.b, c.a) : shape->fill(c.r, c.g, c.b, c.a), "color");
        return;
    }
    tvg::Fill* fill;
    float p[4];
    if (kind == "linear") {
        for (auto& f : p) f = next<float>(in);
        auto* gradient = tvg::LinearGradient::gen();
        check(gradient->linear(p[0], p[1], p[2], p[3]), "linear gradient");
        fill = gradient;
    } else {
        require(kind == "radial", "unknown ink");
        for (int i = 0; i < 3; ++i) p[i] = next<float>(in);
        auto* gradient = tvg::RadialGradient::gen();
        check(gradient->radial(p[0], p[1], p[2], p[0], p[1], 0), "radial gradient");
        fill = gradient;
    }
    std::vector<tvg::Fill::ColorStop> stops(next<size_t>(in));
    for (auto& stop : stops) {
        stop.offset = next<float>(in);
        const auto c = color(in);
        stop.r = c.r; stop.g = c.g; stop.b = c.b; stop.a = c.a;
    }
    check(fill->colorStops(stops.data(), uint32_t(stops.size())), "gradient stops");
    check(line ? shape->strokeFill(fill) : shape->fill(fill), "gradient");
}

struct Scene {
    Pixels pixels;
    tvg::SwCanvas* canvas;
    std::vector<std::vector<Step>> frames;
    int warmup;
};

Scene read(const std::filesystem::path& file, bool partial) {
    std::ifstream in(file);
    const auto word = [&](const char* expected) {
        require(next<std::string>(in) == expected, file.string() + " has no " + expected);
    };
    Scene scene;
    word("size");
    auto& p = scene.pixels;
    p.width = p.stride = next<uint32_t>(in);
    p.height = next<uint32_t>(in);
    p.data.resize(size_t(p.width) * p.height);
    const auto paper = uint32_t(std::stoul(next<std::string>(in), nullptr, 16));
    scene.canvas = tvg::SwCanvas::gen(partial ? tvg::EngineOption::SmartRender : tvg::EngineOption::Default);
    require(scene.canvas != nullptr, "canvas");
    check(scene.canvas->target(p.data.data(), p.stride, p.width, p.height, tvg::ColorSpace::ARGB8888), "target");
    auto* background = tvg::Shape::gen();
    check(background->appendRect(0, 0, float(p.width), float(p.height)), "background");
    check(background->fill(uint8_t(paper >> 16), uint8_t(paper >> 8), uint8_t(paper)), "background color");
    check(scene.canvas->add(background), "add");
    word("items");
    std::vector<tvg::Paint*> items(next<size_t>(in));
    std::map<tvg::Paint*, float> ascents;
    for (auto& item : items) {
        const auto kind = next<std::string>(in);
        if (kind == "text") {
            auto* text = tvg::Text::gen();
            check(text->font("Inter"), "font");
            // ThorVG takes a font size in points and draws it at 96/72 pixels a point.
            check(text->size(next<float>(in) * 72.f / 96.f), "font size");
            auto line = next<std::string>(in);
            std::replace(line.begin(), line.end(), '_', ' ');
            check(text->text(line.c_str()), "text");
            word("solid");
            const auto c = color(in);
            check(text->fill(c.r, c.g, c.b), "text color");
            tvg::TextMetrics metrics;
            check(text->metrics(metrics), "text metrics");
            ascents[text] = metrics.ascent;
            check(text->transform(raised(matrix(in), metrics.ascent)), "text place");
            item = text;
        } else {
            auto* shape = tvg::Shape::gen();
            const bool line = kind == "stroke";
            if (kind == "box") {
                const auto w = next<float>(in), h = next<float>(in), r = next<float>(in);
                check(shape->appendRect(0, 0, w, h, r, r), "box");
            } else {
                require(line || kind == "fill", "unknown item " + kind);
                if (line) {
                    check(shape->strokeWidth(next<float>(in)), "line width");
                    check(shape->strokeCap(tvg::StrokeCap::Round), "line ends");
                    check(shape->strokeJoin(tvg::StrokeJoin::Round), "line corners");
                }
                path(in, shape);
            }
            ink(in, shape, line);
            check(shape->transform(matrix(in)), "place");
            item = shape;
        }
        check(scene.canvas->add(item), "add");
    }
    word("frames");
    scene.frames.resize(next<size_t>(in));
    scene.warmup = next<int>(in);
    for (auto& frame : scene.frames) {
        word("frame");
        frame.resize(next<size_t>(in));
        for (auto& step : frame) {
            const auto kind = next<std::string>(in);
            step.paint = items.at(next<size_t>(in));
            step.moves = kind == "at";
            if (step.moves) {
                step.at = matrix(in);
                if (const auto found = ascents.find(step.paint); found != ascents.end()) step.at = raised(step.at, found->second);
            } else {
                require(kind == "color", "unknown step " + kind);
                step.color = color(in);
            }
        }
    }
    return scene;
}

void draw(tvg::SwCanvas* canvas) {
    check(canvas->update(), "update");
    check(canvas->draw(false), "draw");
    check(canvas->sync(), "sync");
}

} // namespace

int main(int argc, char** argv) try {
    bool smoke = false, local = false, partial = true;
    // ThorVG's workers, beside the thread that draws: the results count that one too, as Ruin's do.
    unsigned threads = std::max(1u, std::thread::hardware_concurrency()) - 1;
    std::string font, only;
    std::filesystem::path scenes, output = "drawing-results";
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
            else if (arg == "--scenes") scenes = value;
            else if (arg == "--out") output = value;
            else if (arg == "--scene") only = value;
            else if (arg == "--threads") threads = unsigned(std::stoul(value));
            else throw std::runtime_error("unknown option " + arg);
        }
    }
    require(smoke || local || std::getenv("CI"), "timings run in cloud CI or through bench/local.py; use --smoke otherwise");
    require(!font.empty() && !scenes.empty(), "--font and --scenes required");
    check(tvg::Initializer::init(threads), "ThorVG initialization");
    const auto font_data = slurp(font);
    check(tvg::Text::load("Inter", font_data.data(), uint32_t(font_data.size()), "ttf", true), "Inter font");
    std::filesystem::create_directories(output);
    std::vector<std::filesystem::path> files;
    for (const auto& entry : std::filesystem::directory_iterator(scenes))
        if (entry.path().extension() == ".scene" && (only.empty() || entry.path().stem() == only)) files.push_back(entry.path());
    std::sort(files.begin(), files.end());
    require(!files.empty(), "no scenes in " + scenes.string());

    std::ostringstream rows;
    std::cout << "| Scene | Backend | Threads | Complete us | p99 us |\n|---|---|--:|--:|--:|\n";
    for (const auto& file : files) {
        const auto key = file.stem().string();
        auto scene = read(file, partial);
        draw(scene.canvas);
        std::vector<double> times;
        for (size_t i = 0; i < scene.frames.size(); ++i) {
            const bool timed = !smoke && int(i) >= scene.warmup;
            Clock::time_point start{};
            if (timed) start = Clock::now();
            for (const auto& step : scene.frames[i]) {
                if (step.moves) check(step.paint->transform(step.at), "move");
                else check(static_cast<tvg::Shape*>(step.paint)->fill(step.color.r, step.color.g, step.color.b, step.color.a), "recolor");
            }
            draw(scene.canvas);
            if (timed) times.push_back(std::chrono::duration<double, std::micro>(Clock::now() - start).count());
        }
        write_bmp(output / (key + ".bmp"), scene.pixels);
        delete scene.canvas;
        if (smoke) {
            std::cout << key << ": drawn; no timing\n";
            continue;
        }
        const auto median = percentile(times, .5), p99 = percentile(times, .99);
        std::cout << "| " << key << " | thorvg-sw | " << threads + 1 << " | " << median << " | " << p99 << " |\n";
        rows << (rows.tellp() > 0 ? ",\n" : "") << "{\"scene\":\"" << key << "\",\"backend\":\"thorvg-sw\",\"threads\":"
            << threads + 1 << ",\"complete_us\":" << median << ",\"p99_us\":" << p99 << '}';
    }
    if (!smoke) std::ofstream(output / "results.json") << "[\n" << rows.str() << "\n]\n";
    check(tvg::Initializer::term(), "ThorVG shutdown");
    return 0;
} catch (const std::exception& e) { std::cerr << e.what() << '\n'; return 1; }
