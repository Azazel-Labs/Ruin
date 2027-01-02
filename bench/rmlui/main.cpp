// Completed frames through RmlUi's own GL3 renderer. Timings are cloud-only.
#include <RmlUi/Core.h>
#include <RmlUi/Core/ElementText.h>
#include "RmlUi_Renderer_GL3.h"
#include "RmlUi_Include_GL3.h"
#include <GLFW/glfw3.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

static void require(bool ok, const std::string& message) {
    if (!ok) throw std::runtime_error(message);
}
struct System : Rml::SystemInterface {
    double time = 0;
    bool diagnostic = false;
    double GetElapsedTime() override { return time; }
    bool LogMessage(Rml::Log::Type type, const Rml::String& message) override {
        std::cerr << message << '\n';
        diagnostic |= type <= Rml::Log::LT_WARNING;
        return true;
    }
};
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
static void capture(const std::filesystem::path& path, int width, int height) {
    std::vector<unsigned char> pixels(size_t(width) * height * 4);
    glReadPixels(0, 0, width, height, GL_RGBA, GL_UNSIGNED_BYTE, pixels.data());
    require(glGetError() == GL_NO_ERROR, "capture failed");
    size_t changed = 0;
    for (size_t i = 0; i < pixels.size(); i += 4) {
        require(pixels[i + 3] == 255, "nonopaque output");
        changed += pixels[i] != pixels[0] || pixels[i + 1] != pixels[1] || pixels[i + 2] != pixels[2];
    }
    require(changed > 100, "blank capture");
    std::ofstream out(path, std::ios::binary);
    const unsigned stride = (unsigned(width) * 3 + 3) & ~3u;
    unsigned char header[54] = {};
    const auto word = [&](int offset, unsigned value) {
        for (int i = 0; i < 4; ++i) header[offset + i] = static_cast<unsigned char>(value >> (8 * i));
    };
    header[0] = 'B'; header[1] = 'M';
    word(2, 54 + stride * height); word(10, 54); word(14, 40);
    word(18, unsigned(width)); word(22, unsigned(height));
    header[26] = 1; header[28] = 24; word(34, stride * height);
    out.write(reinterpret_cast<const char*>(header), sizeof(header));
    std::vector<unsigned char> row(stride);
    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            const auto* pixel = &pixels[(size_t(y) * width + x) * 4];
            row[x * 3] = pixel[2]; row[x * 3 + 1] = pixel[1]; row[x * 3 + 2] = pixel[0];
        }
        out.write(reinterpret_cast<const char*>(row.data()), row.size());
    }
    require(bool(out), "write capture failed");
}

int main(int argc, char** argv) try {
    bool smoke = false, local = false, software = false;
    float scale = 1;
    int frames = 120;
    std::string font, only;
    std::filesystem::path output = "rmlui-results";
    for (int i = 1; i < argc; ++i) {
        const std::string arg = argv[i];
        if (arg == "--smoke") smoke = true;
        // Timings on this machine, asked for by whoever runs bench/local.py on it.
        else if (arg == "--local") local = true;
        else if (arg == "--software") software = true;
        else {
            require(i + 1 < argc, "missing option value");
            const std::string value = argv[++i];
            if (arg == "--font") font = value;
            else if (arg == "--out") output = value;
            else if (arg == "--scale") scale = std::stof(value);
            else if (arg == "--scene") only = value;
            else if (arg == "--frames") frames = std::stoi(value);
            else throw std::runtime_error("unknown option " + arg);
        }
    }
    require(smoke || local || std::getenv("CI"), "timings run in cloud CI or through bench/local.py; use --smoke otherwise");
    require(scale == 1 || scale == 1.5f || scale == 2, "scale must be 1, 1.5, or 2");
    require(frames > 0 && frames < 10000 && !font.empty(), "positive --frames and --font required");
    const int warmup = smoke ? 4 : 30;
    if (smoke) frames = 4;
    require(glfwInit(), "GLFW initialization");
    glfwWindowHint(GLFW_VISIBLE, GLFW_FALSE);
    glfwWindowHint(GLFW_CONTEXT_VERSION_MAJOR, 3);
    glfwWindowHint(GLFW_CONTEXT_VERSION_MINOR, 3);
    glfwWindowHint(GLFW_OPENGL_PROFILE, GLFW_OPENGL_CORE_PROFILE);
    glfwWindowHint(GLFW_ALPHA_BITS, 8);
    auto* window = glfwCreateWindow(int(1280 * scale), int(720 * scale), "RmlUi benchmark", nullptr, nullptr);
    require(window != nullptr, "GL context");
    glfwMakeContextCurrent(window);
    glfwSwapInterval(0);
    require(RmlGL3::Initialize(), "GL loader");
    const std::string adapter = reinterpret_cast<const char*>(glGetString(GL_RENDERER));
    const bool cpu = adapter.find("llvmpipe") != std::string::npos || adapter.find("softpipe") != std::string::npos;
    require(cpu == software, "GL renderer does not match software/hardware request: " + adapter);
    std::filesystem::create_directories(output);
    std::ofstream environment(output / "environment.txt");
    // The device's fields, as the wgpu suites write them: GL can't tell a discrete GPU from an integrated one.
    environment << "RmlUi 6.3 ba95ffe8bfb6370efb2cdcca927eaad4710c5413\nrenderer: " << adapter
        << "\ndevice: " << adapter << "\ndevice type: " << (cpu ? "Cpu" : "Other")
        << "\nbackend: Gl\ndriver: " << glGetString(GL_VENDOR) << "\ndriver info: " << glGetString(GL_VERSION)
        << "\nGL: " << glGetString(GL_VERSION) << "\nscale: " << scale
        << "\nGL3 backend; 2x MSAA; FreeType 2.13.3; hidden backbuffer, no swap/presentation\n"
        << "completion: glFinish included; capture excluded; allocations not instrumented\n";
    std::cout << adapter << '\n';
    System system;
    {
        RenderInterface_GL3 renderer;
        require(bool(renderer), "RmlUi GL3 renderer");
        Rml::SetSystemInterface(&system);
        Rml::SetRenderInterface(&renderer);
        require(Rml::Initialise(), "RmlUi initialization");
        require(Rml::LoadFontFace(font), "Inter font");
        std::ofstream report, json;
        if (!smoke) {
            report.open(output / "results.md"); json.open(output / "results.json");
            report << "| Scene | Backend | Update us | Render us | Complete us | p99 us | Completed |\n"
                << "|---|---|---:|---:|---:|---:|---:|\n";
            json << "[\n";
        }
        bool first = true, found = false;
        for (const std::string scene : {"idle", "redraw", "hover", "counter", "column", "numbers", "scroll", "resize"}) {
            if (!only.empty() && only != scene) continue;
            found = true;
            auto* context = Rml::CreateContext("bench", {int(1280 * scale), int(720 * scale)});
            require(context != nullptr, "context");
            context->SetDensityIndependentPixelRatio(scale);
            std::string html = R"(<rml><head><style>
body{display:block;margin:0;padding:16dp;box-sizing:border-box;width:100%;height:100%;background:#f4f5f7;color:#1c2030;font-family:"Inter Variable";font-size:14dp}
div{display:block}
button{display:block;float:left;height:30dp;box-sizing:border-box;margin-bottom:6dp;padding:0;text-align:center;line-height:28dp;background:#fff;border-width:1dp;border-color:#dde0e8;border-radius:4dp}
button:hover{background:#dce6fa}
#list{width:100%;height:660dp;overflow-y:scroll} #space{position:relative;width:100%;height:300000dp} #rows{position:absolute;left:0;top:0;width:100%}
.row{height:30dp;line-height:30dp;white-space:nowrap}
scrollbarvertical{width:12dp;background:#eee} scrollbarhorizontal{height:12dp;background:#eee}
sliderbar{background:#bbc0ca;border-radius:4dp}
</style></head><body>)";
            if (scene == "scroll") {
                html += "<div id='list'><div id='space'><div id='rows'>";
                for (int i = 0; i < 24; ++i) html += "<div class='row' id='b" + std::to_string(i) + "'>Row</div>";
                html += "</div></div></div>";
            } else for (int i = 0; i < 128; ++i)
                html += "<button id='b" + std::to_string(i) + "'>" + label(i) + "</button>";
            html += "</body></rml>";
            auto* doc = context->LoadDocumentFromMemory(html);
            require(doc != nullptr, "document");
            doc->Show();
            std::vector<Rml::Element*> items;
            for (int i = 0; i < (scene == "scroll" ? 24 : 128); ++i) {
                auto* item = doc->GetElementById("b" + std::to_string(i));
                require(item != nullptr, "item"); items.push_back(item);
            }
            std::vector<double> updates, renders, totals;
            // One label, the first column or the whole grid, as in rendered/app.rs.
            const int end_label = scene == "counter" ? 1 : scene == "column" || scene == "numbers" ? 128 : 0;
            const int step = scene == "column" ? 8 : 1;
            // Keep the text nodes. Updating a counter doesn't need to parse markup.
            std::vector<Rml::ElementText*> labels;
            if (end_label) for (auto* item : items) {
                auto* text = dynamic_cast<Rml::ElementText*>(item->GetFirstChild());
                require(text != nullptr, "button text node");
                labels.push_back(text);
            }
            int completed = 0, width = 1280, previous_row = -1;
            for (int frame = 0; frame < warmup + frames; ++frame) {
                Clock::time_point start{}, updated{}, end{};
                if (!smoke) start = Clock::now();
                bool draw = scene != "idle" || frame == 0;
                if (draw) {
                    system.time = frame / 60.0;
                    width = scene == "resize" && frame % 2 == 0 ? 960 : 1280;
                    context->SetDimensions({int(width * scale), int(720 * scale)});
                    if (scene == "scroll") {
                        int offset = frame * 17 % 200000, row = offset / 30;
                        doc->GetElementById("list")->SetScrollTop(offset * scale);
                        doc->GetElementById("rows")->SetProperty("top", std::to_string(row * 30) + "dp");
                        if (row != previous_row) for (int i = 0; i < 24; ++i) {
                            char text[32]; std::snprintf(text, sizeof(text), "Row %05d", row + i);
                            items[i]->SetInnerRML(text);
                        }
                        previous_row = row;
                    } else {
                        const auto cell = std::to_string((width - 32.f - 42.f) / 8.f) + "dp";
                        for (int i = 0; i < 128; ++i) {
                            if (frame == 0 || scene == "resize") {
                                items[i]->SetProperty("width", cell);
                                items[i]->SetProperty("margin-right", i % 8 == 7 ? "0dp" : "6dp");
                            }
                        }
                        for (int i = 0; i < end_label; i += step) labels[i]->SetText(label(i, frame));
                        if (scene == "hover" && frame > 0) {
                            auto* item = items[frame % 128];
                            const auto pos = item->GetAbsoluteOffset();
                            context->ProcessMouseMove(int(pos.x + item->GetClientWidth() / 2), int(pos.y + item->GetClientHeight() / 2), 0);
                        }
                    }
                    context->Update();
                    if (!smoke) updated = Clock::now();
                    renderer.SetViewport(int(width * scale), int(720 * scale));
                    renderer.BeginFrame(); renderer.Clear(); context->Render(); renderer.EndFrame();
                    glFinish();
                } else if (!smoke) updated = Clock::now();
                if (!smoke) end = Clock::now();
                require(!system.diagnostic, "RmlUi diagnostics invalidate the workload");
                if (smoke && scene != "scroll") for (int i = 0; i < 128; ++i) {
                    auto* item = items[i];
                    const bool changes = scene == "numbers" || (scene == "counter" && i == 0) || (scene == "column" && i % 8 == 0);
                    require(item->GetInnerRML() == label(i, changes ? frame : -1), "button label");
                    const auto pos = item->GetAbsoluteOffset(Rml::BoxArea::Border);
                    const float cell = (width - 32.f - 42.f) / 8.f;
                    require(std::abs(pos.x - (16 + (i % 8) * (cell + 6)) * scale) < 1.5f &&
                        std::abs(pos.y - (16 + (i / 8) * 36) * scale) < 1.5f, "button grid geometry");
                    require(pos.x >= 0 && pos.y >= 0 && pos.x + item->GetClientWidth() <= width * scale + 1 &&
                        pos.y + item->GetClientHeight() <= 720 * scale + 1, "offscreen button");
                }
                if (smoke && scene == "scroll") {
                    int visible = 0;
                    float previous_y = 0;
                    bool first_row = true;
                    for (auto* item : items) {
                        const auto pos = item->GetAbsoluteOffset();
                        require(std::abs(item->GetClientHeight() - 30 * scale) < 1.5f &&
                            std::abs(pos.x - 16 * scale) < 1.5f && item->GetClientWidth() > 1000 * scale,
                            "virtual row geometry: x=" + std::to_string(pos.x) + " height=" +
                            std::to_string(item->GetClientHeight()) + " width=" + std::to_string(item->GetClientWidth()) +
                            " list=" + std::to_string(doc->GetElementById("list")->GetClientWidth()) +
                            " space=" + std::to_string(doc->GetElementById("space")->GetClientWidth()) +
                            " doc=" + std::to_string(doc->GetClientWidth()));
                        require(first_row || std::abs(pos.y - previous_y - 30 * scale) < 1.5f, "virtual row spacing");
                        first_row = false;
                        previous_y = pos.y;
                        visible += pos.y < 676 * scale && pos.y + item->GetClientHeight() > 16 * scale;
                    }
                    require(visible >= 22 && visible <= 24, "virtual list visible row count");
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
            capture(output / (scene + ".bmp"), int(width * scale), int(720 * scale));
            if (smoke) std::cout << scene << ": pixels checked; no timing\n";
            else {
                const double u = percentile(updates, .5), r = percentile(renders, .5), t = percentile(totals, .5), p = percentile(totals, .99);
                report << "| " << scene << " | rmlui-gl3 | " << u << " | " << r << " | " << t << " | " << p << " | " << completed << '/' << frames << " |\n";
                if (!first) json << ",\n";
                first = false;
                json << "{\"scene\":\"" << scene << "\",\"backend\":\"rmlui-gl3\",\"update_us\":" << u << ",\"render_us\":" << r << ",\"complete_us\":" << t << ",\"p99_us\":" << p << ",\"completed\":" << completed << ",\"frames\":" << frames << '}';
            }
            Rml::RemoveContext("bench");
        }
        require(found, "unknown scene");
        if (!smoke) json << "\n]\n";
        Rml::Shutdown();
    }
    RmlGL3::Shutdown(); glfwDestroyWindow(window); glfwTerminate();
    return 0;
} catch (const std::exception& e) { std::cerr << e.what() << '\n'; return 1; }
