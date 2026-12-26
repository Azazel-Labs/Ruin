#pragma once

// Immutable, directly addressed draw roots. No Lumina dependency, so identity,
// collisions and transient-allocation lifetimes can also be tested without a GPU.
#include <array>
#include <cstddef>
#include <cstdint>
#include <utility>
#include <vector>

namespace RuinLumina
{
    struct PaintArgs
    {
        std::uint64_t Instances = 0, Colors = 0, Colds = 0, Clips = 0;
        std::uint64_t Stops = 0, Xforms = 0, Globals = 0, Selectors = 0;
        std::uint32_t Atlas = 0, Images = 0, Layer = 0, MaskLayer = 0;
        std::uint32_t Picture = 0, Reserved = 0;

        auto Key() const
        {
            // Name every field; neither padding nor a hash collision defines identity.
            return std::array<std::uint64_t, 11>{Instances, Colors, Colds, Clips, Stops, Xforms, Globals, Selectors,
                std::uint64_t(Atlas) | (std::uint64_t(Images) << 32),
                std::uint64_t(Layer) | (std::uint64_t(MaskLayer) << 32), std::uint64_t(Picture)};
        }
    };
    static_assert(sizeof(PaintArgs) == 88, "PaintArgs matches RuinPaint.slang");

    struct EffectArgs
    {
        std::uint64_t Instances = 0, Globals = 0;
        auto Key() const { return std::array<std::uint64_t, 2>{Instances, Globals}; }
    };
    static_assert(sizeof(EffectArgs) == 16, "EffectArgs matches RuinFx.slang");

    struct RootStats
    {
        std::uint64_t Requests = 0;
        std::uint64_t Copies = 0;
        std::uint64_t Reuses = 0;
        std::uint64_t PayloadBytes = 0; // excludes RHI alignment/padding
        std::uint64_t TableGrowths = 0;
        std::uint64_t Failures = 0;
    };

    struct RootHash
    {
        template<std::size_t N>
        std::size_t operator()(const std::array<std::uint64_t, N>& Words) const
        {
            std::uint64_t H = 0;
            for (auto Word : Words) H ^= Word + 0x9e3779b97f4a7c15ull + (H << 6) + (H >> 2);
            // Mix high address bits into the bucket index; GPU addresses are aligned.
            H = (H ^ (H >> 30)) * 0xbf58476d1ce4e5b9ull;
            H = (H ^ (H >> 27)) * 0x94d049bb133111ebull;
            return static_cast<std::size_t>(H ^ (H >> 31));
        }
    };

    // One owner, one Draw invocation. Begin() invalidates all GPU addresses, even if
    // the next frame has identical arguments: Lumina may have recycled its ring slot.
    // Clearing this CPU table does not free or overwrite any uploaded root. The RHI
    // owns its immutable bytes until that frame slot's GPU completion fence passes.
    template<class Args, class Hash = RootHash>
    class DrawRoots
    {
        using Key = decltype(Args{}.Key());
        struct Entry { Key Words{}; std::uint64_t Address = 0, Epoch = 0; };
        std::vector<Entry> Table;
        std::uint64_t Epoch = 1;
        std::size_t Count = 0;
        bool Reuse = true;
        RootStats Counters;

        std::size_t Find(const Key& Words) const
        {
            auto At = Hash{}(Words) & (Table.size() - 1);
            while (Table[At].Epoch == Epoch && Table[At].Words != Words) At = (At + 1) & (Table.size() - 1);
            return At;
        }

        void Grow()
        {
            auto Old = std::move(Table);
            Table = std::vector<Entry>(Old.empty() ? 16 : Old.size() * 2);
            for (const auto& E : Old) if (E.Epoch == Epoch) Table[Find(E.Words)] = E;
            ++Counters.TableGrowths;
        }

    public:
        void Begin(bool EnableReuse = true)
        {
            if (++Epoch == 0)
            {
                for (auto& E : Table) E.Epoch = 0;
                Epoch = 1;
            }
            Count = 0;
            Counters = {};
            Reuse = EnableReuse;
        }

        const RootStats& Stats() const { return Counters; }

        // Upload must allocate and copy immutable bytes in the current RHI frame.
        // Its zero return is a failure, never cached. No draw command is combined,
        // reordered or omitted: only the address of an identical root is reused.
        template<class Copy>
        std::uint64_t Get(const Args& A, Copy&& Upload)
        {
            ++Counters.Requests;
            const auto Words = A.Key();
            std::size_t At = 0;
            if (Reuse)
            {
                if (Table.empty()) Grow();
                At = Find(Words);
                if (Table[At].Epoch == Epoch)
                {
                    ++Counters.Reuses;
                    return Table[At].Address;
                }
                if (Count + 1 > Table.size() * 3 / 4)
                {
                    Grow();
                    At = Find(Words);
                }
            }
            const std::uint64_t Address = Upload(A);
            if (!Address) { ++Counters.Failures; return 0; }
            ++Counters.Copies;
            Counters.PayloadBytes += sizeof(Args);
            if (Reuse)
            {
                Table[At] = {Words, Address, Epoch};
                ++Count;
            }
            return Address;
        }
    };
}
