#pragma once

// Immutable heap-slot tables, retained across draws and frame slots. The host
// allocates persistent memory and retires replaced allocations after GPU use.
#include <cstdint>
#include <vector>

namespace SprigLumina
{
    template<class Buffer>
    class ImageSelectors
    {
        Buffer Allocation{};
        std::vector<std::uint32_t> Values;

    public:
        ImageSelectors() = default;
        ImageSelectors(const ImageSelectors&) = delete;
        ImageSelectors& operator=(const ImageSelectors&) = delete;

        // Explicit shutdown while the RHI is alive. Retire must cover every
        // submitted or still-recording command list that can read this buffer.
        template<class Retire>
        void Clear(Retire&& Release)
        {
            if (Allocation.Gpu) Release(Allocation);
            Allocation = {};
            Values.clear();
        }

        // Compare the complete resolved table, including its length. Core edits,
        // atlas replacement and borrowed-slot rebinding all change these values;
        // core pointer identity or a hash alone cannot establish equivalence.
        // Wanted is reusable scratch; on replacement it receives the old values.
        // Upload must return a new, immutable persistent allocation, never edit
        // Allocation in place. A failure leaves the previous generation intact.
        template<class Copy, class Retire>
        std::uint64_t Get(std::vector<std::uint32_t>& Wanted, bool Reuse,
                          Copy&& Upload, Retire&& Release)
        {
            if (Wanted.empty())
            {
                Clear(Release);
                return 0;
            }
            if (Reuse && Allocation.Gpu && Wanted == Values) return Allocation.Gpu;
            auto Next = Upload(Wanted);
            if (!Next.Gpu) return 0;
            if (Allocation.Gpu) Release(Allocation);
            Allocation = Next;
            Values.swap(Wanted);
            return Allocation.Gpu;
        }
    };
}
