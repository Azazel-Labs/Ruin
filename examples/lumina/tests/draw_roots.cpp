#include "../Source/DrawRoots.h"
#include <cassert>
#include <cstdio>
#include <vector>

using namespace RuinLumina;

struct Collisions
{
    template<class T> std::size_t operator()(const T&) const { return 0; }
};

int main()
{
    std::vector<PaintArgs> Stored;
    auto Upload = [&](const PaintArgs& A) { Stored.push_back(A); return std::uint64_t(Stored.size()) * 128; };
    DrawRoots<PaintArgs> Roots;
    Roots.Begin();
    const PaintArgs Base{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13};
    const auto First = Roots.Get(Base, Upload);
    assert(Roots.Get(Base, Upload) == First && Stored.size() == 1);

    // Every independent buffer address and every texture slot matters, including
    // high GPU address bits and high texture-index bits. Returning to an earlier
    // root must work after interleaved effects, host draws or other paint roots.
    std::uint64_t PaintArgs::* const Addresses[] = {&PaintArgs::Instances, &PaintArgs::Colors,
        &PaintArgs::Colds, &PaintArgs::Clips, &PaintArgs::Stops, &PaintArgs::Xforms, &PaintArgs::Globals, &PaintArgs::Selectors};
    for (auto Member : Addresses)
    {
        PaintArgs Changed = Base;
        Changed.*Member += std::uint64_t(1) << 40;
        auto Address = Roots.Get(Changed, Upload);
        assert(Address != First && Roots.Get(Changed, Upload) == Address);
        assert(Roots.Get(Base, Upload) == First);
    }
    std::uint32_t PaintArgs::* const Textures[] = {&PaintArgs::Atlas, &PaintArgs::Images, &PaintArgs::Layer, &PaintArgs::MaskLayer, &PaintArgs::Picture};
    for (auto Member : Textures)
    {
        PaintArgs Changed = Base;
        Changed.*Member += 0x80000000u;
        auto Address = Roots.Get(Changed, Upload);
        assert(Address != First && Roots.Get(Changed, Upload) == Address);
        assert(Roots.Get(Base, Upload) == First);
    }
    assert(Stored.front().Key() == Base.Key()); // no later lookup overwrote an earlier root
    assert(Roots.Stats().Copies == 14 && Roots.Stats().Reuses == 27);
    assert(Roots.Stats().PayloadBytes == Stored.size() * sizeof(PaintArgs));

    // New Draw/frame invocation: never return a pointer into a retired transient
    // generation, even when all record addresses/texture slots remain unchanged.
    Roots.Begin();
    const auto Next = Roots.Get(Base, Upload);
    assert(Next != First && Roots.Stats().Copies == 1 && Roots.Stats().TableGrowths == 0);
    Roots.Begin(false);
    assert(Roots.Get(Base, Upload) != Roots.Get(Base, Upload));
    assert(Roots.Stats().Copies == 2 && Roots.Stats().Reuses == 0 && Roots.Stats().TableGrowths == 0);
    Roots.Begin();
    assert(Roots.Get(Base, [](const PaintArgs&) { return std::uint64_t(0); }) == 0);
    assert(Roots.Stats().Failures == 1 && Roots.Stats().Copies == 0);
    assert(Roots.Get(Base, Upload) != 0 && Roots.Stats().Copies == 1);

    // Forced collisions and several table growths must preserve full-key identity.
    DrawRoots<PaintArgs, Collisions> Crowded;
    std::vector<std::uint64_t> Found;
    Crowded.Begin();
    for (std::uint64_t I = 0; I < 1000; ++I)
    {
        PaintArgs A = Base;
        A.Globals = I * 256;
        Found.push_back(Crowded.Get(A, Upload));
    }
    for (std::uint64_t I = 0; I < Found.size(); ++I)
    {
        PaintArgs A = Base;
        A.Globals = I * 256;
        assert(Crowded.Get(A, Upload) == Found[static_cast<std::size_t>(I)]);
    }
    assert(Crowded.Stats().Copies == 1000 && Crowded.Stats().Reuses == 1000);
    for (int Frame = 0; Frame < 20; ++Frame)
    {
        Crowded.Begin();
        for (std::uint64_t I = 0; I < Found.size(); ++I)
        {
            PaintArgs A = Base;
            A.Globals = I * 256;
            assert(Crowded.Get(A, Upload) != Found[static_cast<std::size_t>(I)]);
        }
        assert(Crowded.Stats().TableGrowths == 0); // retain the CPU table's storage
    }

    DrawRoots<EffectArgs> Effects;
    std::uint64_t EffectCopies = 0;
    auto UploadEffect = [&](const EffectArgs&) { return ++EffectCopies * 16; };
    Effects.Begin();
    auto E = Effects.Get({32, 64}, UploadEffect);
    assert(Effects.Get({32, 64}, UploadEffect) == E);
    assert(Effects.Get({48, 64}, UploadEffect) != E);
    assert(Effects.Get({32, 80}, UploadEffect) != E);
    Effects.Begin();
    assert(Effects.Get({32, 64}, UploadEffect) != E && Effects.Stats().PayloadBytes == 16);
    std::puts("Draw roots: complete keys, collisions, growth, frame reset, bypass and effects passed.");
}
