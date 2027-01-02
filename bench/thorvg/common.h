// What both of ThorVG's runners need: errors, the clock's medians, files, and the pixels drawn into.
#pragma once
#include <thorvg.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <vector>

inline void require(bool ok, const std::string& message) {
    if (!ok) throw std::runtime_error(message);
}
inline void check(tvg::Result result, const std::string& what) {
    require(result == tvg::Result::Success, what + " failed (ThorVG result " + std::to_string(int(result)) + ")");
}
using Clock = std::chrono::steady_clock;
inline double percentile(std::vector<double> v, double p) {
    std::sort(v.begin(), v.end());
    return v[std::min(v.size() - 1, size_t(std::ceil(p * v.size())) - 1)];
}
inline std::string slurp(const std::filesystem::path& path) {
    std::ifstream in(path, std::ios::binary);
    require(bool(in), "can't read " + path.string());
    return {std::istreambuf_iterator<char>(in), std::istreambuf_iterator<char>()};
}

struct Pixels {
    std::vector<uint32_t> data;
    uint32_t stride, width, height;
    uint32_t at(float x, float y, float scale) const {
        return data[size_t(y * scale) * stride + size_t(x * scale)];
    }
};
inline void write_bmp(const std::filesystem::path& path, const Pixels& p) {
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
