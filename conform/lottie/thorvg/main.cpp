// Draws every case of the Lottie conformance suite with ThorVG's CPU engine, as Sprig's harness draws them: each
// listed frame at twice the composition's size, side by side in one image, straight-alpha RGBA on nothing.
//
//     sprig-thorvg-lottie <conform/lottie> <out dir> [--font <family>=<file.ttf>]... [--filter <text>]
//
// Writes <out dir>/<case>.pam (a Netpbm RGB_ALPHA image) per case; `cargo run -p sprig-conform -- --lottie
// --references <out dir>` compares them with the committed references and Sprig's drawing, and `--bless-references`
// turns them into the PNGs in conform/lottie/reference.
#include <thorvg.h>
#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <iterator>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace fs = std::filesystem;

// How much larger than the composition each frame is drawn (conform/src/lottie.rs's SCALE).
constexpr float SCALE = 2.0f;

static void require(bool ok, const std::string& message) {
    if (!ok) throw std::runtime_error(message);
}
static void check(tvg::Result result, const std::string& what) {
    require(result == tvg::Result::Success, what + " failed (ThorVG result " + std::to_string(int(result)) + ")");
}
static std::string slurp(const fs::path& path) {
    std::ifstream in(path, std::ios::binary);
    require(bool(in), "can't read " + path.string());
    return {std::istreambuf_iterator<char>(in), std::istreambuf_iterator<char>()};
}

struct Case {
    std::string name;
    std::vector<float> frames;
};

// cases.txt: `<name> <frame>,<frame>,... <tolerance>` per line, `#` starting a comment.
static std::vector<Case> read_cases(const fs::path& file) {
    std::vector<Case> cases;
    std::istringstream text(slurp(file));
    std::string line;
    while (std::getline(text, line)) {
        line = line.substr(0, line.find('#'));
        std::istringstream words(line);
        Case c;
        std::string frames;
        if (!(words >> c.name >> frames)) continue;
        std::istringstream list(frames);
        std::string f;
        while (std::getline(list, f, ',')) c.frames.push_back(std::stof(f));
        cases.push_back(c);
    }
    return cases;
}

static void draw(const fs::path& home, const Case& c, const fs::path& out) {
    auto json = slurp(home / "cases" / (c.name + ".json"));
    auto* animation = tvg::Animation::gen();
    auto* picture = animation->picture();
    // The case's folder is where relative asset paths resolve from, as a page's are from its file.
    auto dir = (home / "cases").string() + "/";
    check(picture->load(json.data(), uint32_t(json.size()), "lottie+json", dir.c_str(), true), c.name + " load");
    float w = 0, h = 0;
    check(picture->size(&w, &h), "size");
    const uint32_t fw = uint32_t(w * SCALE + 0.5f), fh = uint32_t(h * SCALE + 0.5f);
    check(picture->size(float(fw), float(fh)), "resize");
    const uint32_t n = uint32_t(c.frames.size()), width = fw * n;
    std::vector<uint32_t> strip(size_t(width) * fh, 0);
    std::vector<uint32_t> frame(size_t(fw) * fh, 0);
    auto* canvas = tvg::SwCanvas::gen();
    check(canvas->target(frame.data(), fw, fw, fh, tvg::ColorSpace::ABGR8888S), "target");
    check(canvas->add(picture), "add");
    for (uint32_t k = 0; k < n; ++k) {
        auto r = animation->frame(c.frames[k]);
        require(r == tvg::Result::Success || r == tvg::Result::InsufficientCondition, c.name + " frame");
        std::fill(frame.begin(), frame.end(), 0u);
        check(canvas->update(), "update");
        check(canvas->draw(true), "draw");
        check(canvas->sync(), "sync");
        for (uint32_t y = 0; y < fh; ++y)
            std::copy_n(frame.data() + size_t(y) * fw, fw, strip.data() + size_t(y) * width + size_t(k) * fw);
    }
    delete canvas;
    delete animation;
    // ABGR as a little-endian word is R, G, B, A in memory.
    std::ofstream file(out / (c.name + ".pam"), std::ios::binary);
    file << "P7\nWIDTH " << width << "\nHEIGHT " << fh << "\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n";
    for (uint32_t px : strip) {
        const char bytes[4] = {char(px & 0xff), char((px >> 8) & 0xff), char((px >> 16) & 0xff), char(px >> 24)};
        file.write(bytes, 4);
    }
    require(bool(file), "can't write " + c.name + ".pam");
}

int main(int argc, char** argv) {
    try {
        require(argc >= 3, "usage: sprig-thorvg-lottie <conform/lottie> <out dir> [--font <family>=<file>]... "
                           "[--filter <text>]");
        const fs::path home = argv[1], out = argv[2];
        fs::create_directories(out);
        check(tvg::Initializer::init(0), "ThorVG initialization");
        std::string filter;
        std::vector<std::string> fonts;
        for (int i = 3; i + 1 < argc; i += 2) {
            const std::string flag = argv[i], value = argv[i + 1];
            if (flag == "--font") {
                auto eq = value.find('=');
                require(eq != std::string::npos, "--font takes <family>=<file>");
                fonts.push_back(slurp(value.substr(eq + 1)));
                auto& data = fonts.back();
                check(tvg::Text::load(value.substr(0, eq).c_str(), data.data(), uint32_t(data.size()), "ttf", true),
                      "font " + value);
            } else if (flag == "--filter") {
                filter = value;
            } else {
                throw std::runtime_error("unknown argument " + flag);
            }
        }
        int drawn = 0;
        for (const auto& c : read_cases(home / "cases.txt")) {
            if (!filter.empty() && c.name.find(filter) == std::string::npos) continue;
            draw(home, c, out);
            ++drawn;
        }
        tvg::Initializer::term();
        std::cout << "ThorVG 1.1.4 drew " << drawn << " cases into " << out.string() << "\n";
        return 0;
    } catch (const std::exception& e) {
        std::cerr << "error: " << e.what() << "\n";
        return 1;
    }
}
