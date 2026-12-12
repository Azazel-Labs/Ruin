#include "../Source/ImageSelectors.h"
#include <cassert>
#include <cstdio>
#include <vector>

struct Buffer { std::uint64_t Gpu = 0; };

int main()
{
    // Keep retired generations until a simulated completion fence, just as the
    // engine must. Earlier recorded commands still see their original values.
    std::vector<std::vector<std::uint32_t>> Stored;
    std::vector<std::uint64_t> Retired;
    auto Upload = [&](const auto& Values) {
        Stored.push_back(Values);
        return Buffer{Stored.size()};
    };
    auto Retire = [&](Buffer B) { Retired.push_back(B.Gpu); };
    SprigLumina::ImageSelectors<Buffer> Cache;
    std::vector<std::uint32_t> Wanted = {10, 20, 10, 30};
    const auto First = Cache.Get(Wanted, true, Upload, Retire);
    assert(First && Retired.empty());
    for (int Frame = 0; Frame < 12; ++Frame)
    {
        Wanted = {10, 20, 10, 30};
        assert(Cache.Get(Wanted, true, Upload, Retire) == First);
        assert(Stored.size() == 1 && Retired.empty());
    }
    // Same count, rebound source; then atlas slots, reordering, growth, shrink.
    for (const auto& Values : std::vector<std::vector<std::uint32_t>>{
             {10, 99, 10, 30}, {11, 99, 11, 30}, {11, 30, 11, 99},
             {11, 30, 11, 99, 0}, {11, 30}})
    {
        Wanted = Values;
        const auto Address = Cache.Get(Wanted, true, Upload, Retire);
        assert(Address == Stored.size());
        assert(Stored.back() == Values && Retired.size() + 1 == Stored.size());
        assert((Stored[First - 1] == std::vector<std::uint32_t>{10, 20, 10, 30}));
        Wanted = Values;
        assert(Cache.Get(Wanted, true, Upload, Retire) == Address);
    }
    const auto Before = Stored.size();
    Wanted = {11, 30};
    assert(Cache.Get(Wanted, false, Upload, Retire) == Before + 1);
    // A failed replacement cannot cache new contents or retire the live buffer.
    Wanted = {99};
    const auto RetireCount = Retired.size();
    assert(!Cache.Get(Wanted, true, [](const auto&) { return Buffer{}; }, Retire));
    assert(Retired.size() == RetireCount);
    Wanted = {11, 30};
    assert(Cache.Get(Wanted, true, Upload, Retire) == Before + 1);
    Wanted = {99};
    assert(Cache.Get(Wanted, true, Upload, Retire) == Before + 2);
    // Removing external images retires once; the next scene has a new generation.
    Wanted.clear();
    assert(!Cache.Get(Wanted, true, Upload, Retire));
    assert(Retired.size() == Stored.size());
    Cache.Clear(Retire);
    assert(Retired.size() == Stored.size());
    Wanted = {99};
    assert(Cache.Get(Wanted, true, Upload, Retire) == Before + 3);
    Cache.Clear(Retire);
    assert(Retired.size() == Stored.size());
    for (std::size_t I = 0; I < Retired.size(); ++I) assert(Retired[I] == I + 1);
    std::puts("Retained image selectors: reuse, replacement, failure and retirement passed");
}
