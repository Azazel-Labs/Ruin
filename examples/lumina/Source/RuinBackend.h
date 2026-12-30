#pragma once

// Ruin's backend half, on Lumina's RHI: what turns the draw data of Ruin's C API (ruin.h) into Lumina's buffers, textures
// and draws. RuinDemo.cpp draws a page over a window with it, and RuinWorldPanel.h into a world.

#include "Core/Templates/LuminaTemplate.h"
#include "Memory/Memory.h"
#include "Renderer/RHI.h"
#include "Renderer/RHICore.h"
#include "Renderer/ShaderCompiler.h"

#include <ruin.h>
#include "DrawRoots.h"
#include "ImageSelectors.h"

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <string>
#include <tuple>
#include <unordered_map>
#include <utility>
#include <vector>

namespace RuinLumina
{
    using namespace Lumina;
    using RHI::GPUPtr;

    using FRuinArgs = PaintArgs;
    using FRuinFxArgs = EffectArgs;

    inline void Check(bool bOk, const char* What)
    {
        if (!bOk)
        {
            const RuinStr Error = ruin_last_error();
            std::fprintf(stderr, "FAILED: %s: %.*s\n", What, (int)Error.len, Error.ptr ? Error.ptr : "");
            std::exit(1);
        }
    }

    inline void CheckStatus(RuinStatus Status, const char* What)
    {
        Check(Status == RUIN_OK, What);
    }

    inline std::string ReadText(const std::string& Path)
    {
        std::ifstream File(Path, std::ios::binary);
        std::stringstream Text;
        Text << File.rdbuf();
        return Text.str();
    }

    // Queues an entry point for Lumina's shader compiler, which has it in `Spirv`, empty if it failed, by the end of its Flush.
    inline void QueueSpirv(const std::string& Source, const char* EntryPoint, const std::string& DebugName,
                           TVector<uint32>& Spirv)
    {
        FShaderCompileOptions Options;
        Options.DebugName = FString(DebugName.c_str());
        Options.EntryPoint = EntryPoint;
        Options.bGenerateReflectionData = false;

        Global::GShaderCompiler->CompilerShaderRaw(FString(Source.c_str()), Options,
            [&Spirv](FShaderHeader Header) { Spirv = Move(Header.Binaries); });
    }

    inline RHI::FShaderSource ShaderSource(const TVector<uint32>& Spirv, const char* EntryPoint)
    {
        return RHI::FShaderSource
        {
            .Source     = TSpan<const std::byte>(reinterpret_cast<const std::byte*>(Spirv.GetData()),
                                                 Spirv.Num() * sizeof(uint32)),
            .EntryPoint = EntryPoint,
        };
    }

    // A vertex and a fragment program, compiled once, made into a pipeline per color format on demand.
    class FPipelineSet
    {
    public:
        bool Compile(const std::string& Source, const char* Vertex, const char* Fragment, const char* Name,
                     bool bPremultipliedBlend, RHI::ETopology InTopology = RHI::ETopology::TriangleStrip)
        {
            // What another page had compiled is compiled: the second one opens at once. Never freed, as the game may end first.
            using FSpirv = std::pair<TVector<uint32>, TVector<uint32>>;
            static auto& Made = *new std::unordered_map<std::string, FSpirv>;
            const std::string Key = std::string(Vertex) + " " + Fragment + "\n" + Source;
            if (const auto Before = Made.find(Key); Before != Made.end())
            {
                Describe(Vertex, Fragment, Name, bPremultipliedBlend, InTopology);
                std::tie(VertexSpirv, FragmentSpirv) = Before->second;
                return true;
            }
            Queue(Source, Vertex, Fragment, Name, bPremultipliedBlend, InTopology);
            Global::GShaderCompiler->Flush();
            if (!Compiled())
            {
                return false;
            }
            Made.emplace(Key, FSpirv(VertexSpirv, FragmentSpirv));
            return true;
        }

        // Starts to compile it: several at once take about as long as the slowest. It stays where it is until the shader
        // compiler's Flush, and then Compiled says how it went.
        void Queue(const std::string& Source, const char* Vertex, const char* Fragment, const char* Name,
                   bool bPremultipliedBlend, RHI::ETopology InTopology = RHI::ETopology::TriangleStrip)
        {
            Describe(Vertex, Fragment, Name, bPremultipliedBlend, InTopology);
            QueueSpirv(Source, Vertex, std::string(Name) + ".Vertex", VertexSpirv);
            QueueSpirv(Source, Fragment, std::string(Name) + ".Fragment", FragmentSpirv);
        }

        bool Compiled() const
        {
            if (VertexSpirv.IsEmpty() || FragmentSpirv.IsEmpty())
            {
                std::fprintf(stderr, "Failed to compile '%s'.\n", DebugName);
                return false;
            }
            return true;
        }

        RHI::FPipelineH For(EFormat Format)
        {
            for (const FEntry& Entry : Entries)
            {
                if (Entry.Format == Format)
                {
                    return Entry.Pipeline;
                }
            }
            RHI::FColorTarget ColorTarget { .Format = Format };
            if (bBlend)
            {
                // Premultiplied alpha over what's there, as every Ruin backend draws.
                ColorTarget.Blend = RHI::FBlendDesc
                {
                    .bBlendEnable   = true,
                    .ColorOp        = RHI::EBlend::Add,
                    .SrcColorFactor = RHI::EFactor::One,
                    .DstColorFactor = RHI::EFactor::OneMinusSrcAlpha,
                    .AlphaOp        = RHI::EBlend::Add,
                    .SrcAlphaFactor = RHI::EFactor::One,
                    .DstAlphaFactor = RHI::EFactor::OneMinusSrcAlpha,
                };
            }
            RHI::FRasterDesc Raster;
            Raster.Topology = Topology;
            Raster.ColorTargets = TSpan<const RHI::FColorTarget>(&ColorTarget, 1);
            Raster.DebugName = DebugName;
            const RHI::FPipelineH Pipeline = RHI::CreateGraphicsPipeline(
                ShaderSource(VertexSpirv, VertexEntry), ShaderSource(FragmentSpirv, FragmentEntry), Raster);
            Entries.push_back({ Format, Pipeline });
            return Pipeline;
        }

        void Shutdown()
        {
            for (const FEntry& Entry : Entries)
            {
                if (RHI::IsValid(Entry.Pipeline))
                {
                    RHI::Retire(Entry.Pipeline);
                }
            }
            Entries.clear();
        }

    private:
        void Describe(const char* Vertex, const char* Fragment, const char* Name, bool bPremultipliedBlend, RHI::ETopology InTopology)
        {
            VertexEntry = Vertex;
            FragmentEntry = Fragment;
            DebugName = Name;
            bBlend = bPremultipliedBlend;
            Topology = InTopology;
        }

        struct FEntry
        {
            EFormat         Format;
            RHI::FPipelineH Pipeline;
        };

        TVector<uint32>     VertexSpirv;
        TVector<uint32>     FragmentSpirv;
        const char*         VertexEntry = "";
        const char*         FragmentEntry = "";
        const char*         DebugName = "";
        bool                bBlend = false;
        RHI::ETopology      Topology = RHI::ETopology::TriangleStrip;
        std::vector<FEntry> Entries;
    };

    inline void BeginPass(RHI::FCmdListH CL, RHI::FTextureH Target, uint32 Width, uint32 Height, RHI::ELoadOp Load,
                   const float Clear[4])
    {
        RHI::FRenderAttachment Color
        {
            .Texture = Target,
            .LoadOp  = Load,
            .StoreOp = RHI::EStoreOp::Store,
        };
        for (int Channel = 0; Channel < 4; ++Channel)
        {
            Color.Color[Channel] = Clear ? Clear[Channel] : 0.0f;
        }
        const RHI::FRenderPassDesc Pass
        {
            .ColorAttachments = TSpan<const RHI::FRenderAttachment>(&Color, 1),
            .RenderArea       = FUIntVector2(Width, Height),
        };
        const RHI::FRect Whole { 0, (int)Width, 0, (int)Height };
        RHI::CmdBeginRenderPass(CL, Pass);
        RHI::CmdSetDepthStencil(CL, RHI::FDepthStencilDesc{});
        RHI::CmdSetCullMode(CL, RHI::ECullMode::None);
        RHI::CmdSetFrontFace(CL, RHI::EFrontFace::CCW);
        RHI::CmdSetViewport(CL, Whole);
        RHI::CmdSetScissor(CL, Whole);
    }

    struct FTexture
    {
        RHI::FTextureH Texture;
        uint32         Slot   = 0;
        uint32         Width  = 0;
        uint32         Height = 0;
        uint32         Layers = 0; // of an array, 0 for a texture alone
    };

    inline FTexture MakeTexture(uint32 Width, uint32 Height, EFormat Format, RHI::EImageUsageFlags Usage, const char* Name,
                         uint32 Layers = 0)
    {
        FTexture Out;
        RHI::FTextureDesc Desc;
        Desc.Type = Layers > 0 ? RHI::ETextureType::Tex2DArray : RHI::ETextureType::Tex2D;
        Desc.Dimension = FUIntVector3(Width, Height, 1);
        Desc.LayerCount = std::max<uint32>(Layers, 1);
        Desc.Format = Format;
        Desc.Usage = Usage;
        Out.Texture = RHI::CreateTexture(Desc);
        RHI::SetDebugName(Out.Texture, Name);
        Out.Slot = RHI::HeapWriteTexture(RHI::GetGlobalHeap(), Out.Texture);
        Out.Width = Width;
        Out.Height = Height;
        Out.Layers = Layers;
        return Out;
    }

    inline void FreeTexture(FTexture& Texture)
    {
        if (RHI::IsValid(Texture.Texture))
        {
            RHI::RetireSampledSlot(Texture.Slot);
            RHI::Retire(Texture.Texture);
        }
        Texture = FTexture{};
    }

    // Ruin's backend half, on Lumina's RHI.
    class FRuinBackend
    {
    public:
        FPipelineSet Paint;
        FPipelineSet Effects;
        uint32 RootEffects = 0;
        uint32 LayerEffects = 0;
        uint32 TextureDraws = 0;
        bool BatchTextures = false; // enabled only with the matching shader/device feature
        uint64 SelectorBytes = 0;
        bool ReuseSelectors = true; // false only for the independent self-test rendering
        bool ReuseRoots = true; // false only for the independent self-test rendering
        RuinLumina::RootStats RootStats() const
        {
            auto A = PaintRoots.Stats();
            const auto& B = EffectRoots.Stats();
            A.Requests += B.Requests;
            A.Copies += B.Copies;
            A.Reuses += B.Reuses;
            A.PayloadBytes += B.PayloadBytes;
            A.TableGrowths += B.TableGrowths;
            A.Failures += B.Failures;
            return A;
        }
        // Borrowed bindless slots of the engine's own textures by the keys pages were given. The engine owns and
        // synchronizes the textures. They have one mip level here; with more, a slot is a view of the level Ruin asks for
        // (RuinTextureWrite::level).
        std::unordered_map<uint64, uint32> TextureSources;

        // A picture with a texture of its own, by Ruin's id: Ruin's, or the engine's by its key.
        struct FPicture
        {
            FTexture Own;
            uint64   Key = 0;
        };
        std::unordered_map<uint32, FPicture> Pictures;

        uint32 PictureSlot(uint32 Id) const
        {
            const auto Picture = Pictures.find(Id);
            Check(Picture != Pictures.end(), "resolve a picture's id");
            if (Picture->second.Key == 0)
            {
                return Picture->second.Own.Slot;
            }
            const auto Source = TextureSources.find(Picture->second.Key);
            Check(Source != TextureSources.end(), "resolve engine texture key");
            return Source->second;
        }

        // The host's drawing for a <canvas>, called between Ruin's render passes with none open.
        using FHostDraw = void (*)(void* User, RHI::FCmdListH CL, RHI::FTextureH Target, EFormat Format,
                                   const RuinHostPlace& Place);

        void Shutdown()
        {
            ImageSelectors.Clear([](const auto& Buffer) { RHI::Retire(Buffer); });
            for (RHI::FGPUAllocation& Buffer : Buffers)
            {
                if (Buffer)
                {
                    RHI::Retire(Buffer);
                }
                Buffer = {};
            }
            FreeTexture(Atlas);
            FreeTexture(Images);
            FreeTexture(Empty);
            for (auto& [Id, Picture] : Pictures)
            {
                FreeTexture(Picture.Own);
            }
            Pictures.clear();
            for (FTexture& Target : Targets)
            {
                FreeTexture(Target);
            }
            Targets.clear();
            Paint.Shutdown();
            Effects.Shutdown();
        }

        // Steps 1 to 3 of the contract: buffers and atlases big enough, the writes copied, a texture per target.
        // Returns the bytes uploaded.
        uint64 Upload(RHI::FCmdListH CL, RuinCore* Core)
        {
            // Last frame's draws may still be reading what this frame overwrites.
            RHI::CmdBarrier(CL, RHI::EStageFlags::AllCommands, RHI::EAccessFlags::Any,
                            RHI::EStageFlags::Transfer, RHI::EAccessFlags::TransferWrite);
            bool bCleared = false;
            const float Zero[4] = { 0.0f, 0.0f, 0.0f, 0.0f };

            if (!RHI::IsValid(Empty.Texture))
            {
                Empty = MakeTexture(1, 1, EFormat::RGBA8_UNORM,
                                    RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::TransferDst, "Ruin empty");
                RHI::CmdClearTexture(CL, Empty.Texture, Zero);
                bCleared = true;
            }

            for (uint32 B = 0; B < RUIN_BUFFER_COUNT; ++B)
            {
                const uint64 Need = std::max<uint64>(ruin_core_capacity(Core, B), 256);
                if (Need > Buffers[B].Size)
                {
                    // Ruin writes a grown buffer whole again, so the old contents needn't move.
                    if (Buffers[B])
                    {
                        RHI::Retire(Buffers[B]);
                    }
                    Buffers[B] = RHI::Malloc(Need, RHI::EMemoryType::GPUOnly);
                }
            }

            // An atlas of another size starts empty: Ruin sends every mask again. One with more layers starts with the
            // old one's: Ruin sends only new masks.
            const uint32 Side = std::max<uint32>(ruin_core_atlas_size(Core), 1);
            const uint32 Layers = std::max<uint32>(ruin_core_atlas_layers(Core), 1);
            if (Atlas.Width != Side || Atlas.Layers != Layers)
            {
                FTexture Old = Atlas;
                Atlas = MakeTexture(Side, Side, EFormat::R8_UNORM,
                                    RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::TransferDst |
                                        RHI::EImageUsageFlags::TransferSrc, "Ruin atlas", Layers);
                RHI::CmdClearTexture(CL, Atlas.Texture, Zero);
                if (Old.Width == Side && Old.Layers < Layers)
                {
                    RHI::CmdBarrier(CL, RHI::EStageFlags::Transfer, RHI::EAccessFlags::TransferWrite,
                                    RHI::EStageFlags::Transfer, RHI::EAccessFlags::Any);
                    RHI::FTextureSlice Slice;
                    Slice.LayerCount = Old.Layers;
                    Slice.Extent = FUIntVector3(Side, Side, 1);
                    RHI::CmdCopyTexture(CL, Old.Texture, Slice, Atlas.Texture, Slice);
                }
                FreeTexture(Old);
                bCleared = true;
            }

            size_t MaskCount = 0;
            const RuinAtlasWrite* Masks = ruin_core_atlas_writes(Core, &MaskCount);
            size_t ImageCount = 0;
            const RuinAtlasWrite* ImageWrites = ruin_core_image_writes(Core, &ImageCount);
            const uint32 ImageSide = ruin_core_image_atlas_size(Core);
            if ((ImageCount > 0 || !RHI::IsValid(Images.Texture)) && Images.Width != std::max<uint32>(ImageSide, 1))
            {
                FreeTexture(Images);
                Images = MakeTexture(std::max<uint32>(ImageSide, 1), std::max<uint32>(ImageSide, 1), EFormat::RGBA8_UNORM,
                                     RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::TransferDst, "Ruin images");
                RHI::CmdClearTexture(CL, Images.Texture, Zero);
                bCleared = true;
            }
            if (bCleared)
            {
                RHI::Barriers::TransferToTransfer(CL);
            }

            // Pictures' own textures: those nothing draws any more go, then the new ones are made. They're RGBA8, as
            // ruin_core_set_reads_blocks wasn't called; an engine that reads BC formats keeps such files compressed.
            size_t DropCount = 0;
            const uint32_t* Drops = ruin_core_texture_drops(Core, &DropCount);
            for (size_t I = 0; I < DropCount; ++I)
            {
                if (const auto Picture = Pictures.find(Drops[I]); Picture != Pictures.end())
                {
                    FreeTexture(Picture->second.Own);
                    Pictures.erase(Picture);
                }
            }
            size_t PictureCount = 0;
            const RuinTextureWrite* PictureWrites = ruin_core_texture_writes(Core, &PictureCount);
            for (size_t I = 0; I < PictureCount; ++I)
            {
                const RuinTextureWrite& W = PictureWrites[I];
                FPicture& Picture = Pictures[W.id];
                FreeTexture(Picture.Own);
                // A 3D view's key is one the engine never gave: its pixels are Ruin's to upload.
                Picture.Key = W.key != 0 && TextureSources.contains(W.key) ? W.key : 0;
                if (Picture.Key == 0)
                {
                    Picture.Own = MakeTexture(W.width, W.height, EFormat::RGBA8_UNORM,
                                              RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::TransferDst,
                                              "Ruin picture");
                }
            }

            size_t WriteCount = 0;
            const RuinBufferWrite* Writes = ruin_core_writes(Core, &WriteCount);

            // Everything staged in one block of the frame's transient memory, or a buffer of its own when big.
            uint64 Total = 0;
            for (size_t I = 0; I < WriteCount; ++I)
            {
                Total += (Writes[I].len + 15) & ~uint64(15);
            }
            for (size_t I = 0; I < MaskCount; ++I)
            {
                Total += (Masks[I].len + 15) & ~uint64(15);
            }
            for (size_t I = 0; I < ImageCount; ++I)
            {
                Total += (ImageWrites[I].len + 15) & ~uint64(15);
            }
            for (size_t I = 0; I < PictureCount; ++I)
            {
                Total += Pictures[PictureWrites[I].id].Key == 0 ? (PictureWrites[I].len + 15) & ~uint64(15) : 0;
            }

            if (Total > 0)
            {
                std::byte* Cpu = nullptr;
                GPUPtr Gpu = 0;
                RHI::FGPUAllocation Staging;
                if (Total <= kTransientLimit)
                {
                    const RHI::FTransientAlloc Alloc = RHI::AllocTransient(Total, 16);
                    Cpu = static_cast<std::byte*>(Alloc.Cpu);
                    Gpu = Alloc.Gpu;
                }
                else
                {
                    Staging = RHI::Malloc(Total, 16, RHI::EMemoryType::CPUWrite);
                    Cpu = Staging.Cpu;
                    Gpu = Staging.Gpu;
                }

                uint64 At = 0;
                std::vector<RHI::FBufferCopy> Copies;
                Copies.reserve(WriteCount);
                for (size_t I = 0; I < WriteCount; ++I)
                {
                    const RuinBufferWrite& W = Writes[I];
                    std::memcpy(Cpu + At, W.data, W.len);
                    Copies.emplace_back(Buffers[W.buffer].Sub(W.offset, W.len), RHI::FGPURange{ Gpu + At, W.len });
                    At += (W.len + 15) & ~uint64(15);
                }
                if (!Copies.empty())
                {
                    RHI::CmdMemcpyBatch(CL, TSpan<const RHI::FBufferCopy>(Copies.data(), (int32)Copies.size()));
                }
                auto CopyTexels = [&](const RuinAtlasWrite* List, size_t Count, const FTexture& Dest)
                {
                    for (size_t I = 0; I < Count; ++I)
                    {
                        const RuinAtlasWrite& W = List[I];
                        std::memcpy(Cpu + At, W.pixels, W.len);
                        RHI::FTextureSlice Slice;
                        Slice.Layer = W.layer;
                        Slice.Offset = FUIntVector3(W.x, W.y, 0);
                        Slice.Extent = FUIntVector3(W.width, W.height, 1);
                        RHI::CmdCopyMemoryToTexture(CL, RHI::FGPURange{ Gpu + At, W.len }, W.width, Dest.Texture, Slice);
                        At += (W.len + 15) & ~uint64(15);
                    }
                };
                CopyTexels(Masks, MaskCount, Atlas);
                CopyTexels(ImageWrites, ImageCount, Images);
                for (size_t I = 0; I < PictureCount; ++I)
                {
                    const RuinTextureWrite& W = PictureWrites[I];
                    const FPicture& Picture = Pictures[W.id];
                    if (Picture.Key == 0)
                    {
                        const RuinAtlasWrite Whole { 0, 0, W.width, W.height, 0, W.pixels, W.len };
                        CopyTexels(&Whole, 1, Picture.Own);
                    }
                }

                if (Staging)
                {
                    RHI::Retire(Staging);
                }
            }
            CheckStatus(ruin_core_clear_writes(Core), "clear the writes");

            // Step 3: a texture for each layer target, of its size.
            size_t TargetCount = 0;
            const RuinSize* Sizes = ruin_core_targets(Core, &TargetCount);
            for (size_t T = TargetCount; T < Targets.size(); ++T)
            {
                FreeTexture(Targets[T]);
            }
            Targets.resize(TargetCount);
            for (size_t T = 0; T < TargetCount; ++T)
            {
                const uint32 W = std::max<uint32>(Sizes[T].width, 1);
                const uint32 H = std::max<uint32>(Sizes[T].height, 1);
                if (Targets[T].Width != W || Targets[T].Height != H)
                {
                    FreeTexture(Targets[T]);
                    // Copies in and out too, for backdrop filters.
                    Targets[T] = MakeTexture(W, H, EFormat::RGBA8_UNORM,
                                             RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::ColorAttachment |
                                                 RHI::EImageUsageFlags::TransferSrc | RHI::EImageUsageFlags::TransferDst,
                                             "Ruin layer");
                }
            }

            RHI::CmdBarrier(CL, RHI::EStageFlags::Transfer, RHI::EAccessFlags::TransferWrite,
                            RHI::EStageFlags::VertexShader | RHI::EStageFlags::PixelShader, RHI::EAccessFlags::ShaderRead);
            return Total;
        }

        // Step 4: the targets from the last to the first, then the root, unless there's none. `bOverlay` keeps what the root has (the
        // engine's frame) and draws over it, where the contract clears it to the canvas color.
        void Draw(RHI::FCmdListH CL, RuinCore* Core, RuinDocument* Doc, RHI::FTextureH Root, EFormat RootFormat,
                  uint32 RootWidth, uint32 RootHeight, bool bOverlay, FHostDraw Host, void* User)
        {
            // Never carry transient addresses into another invocation/frame slot.
            // Within this draw, the complete key catches any buffer/texture replacement.
            PaintRoots.Begin(ReuseRoots);
            EffectRoots.Begin(ReuseRoots);
            RootEffects = LayerEffects = 0;
            TextureDraws = 0;
            SelectorBytes = 0;
            if (!ruin_core_is_prepared(Core))
            {
                return;
            }
            const uint32 PassCount = ruin_core_pass_count(Core);
            Selectors = 0;
            size_t SourceCount = 0;
            const auto* Sources = BatchTextures ? ruin_core_texture_sources(Core, &SourceCount) : nullptr;
            if (BatchTextures && SourceCount)
            {
                TextureSlots.assign(ruin_core_instance_count(Core), Images.Slot);
                for (size_t I = 0; I < SourceCount; ++I)
                {
                    Check(Sources[I].instance < TextureSlots.size(), "validate texture selector index");
                    if (Sources[I].pass == RUIN_NO_PASS)
                    {
                        TextureSlots[Sources[I].instance] = PictureSlot(Sources[I].texture);
                        ++TextureDraws;
                    }
                    else
                    {
                        RuinPass Source;
                        CheckStatus(ruin_core_pass(Core, Sources[I].pass, &Source), "resolve layer selector");
                        Check(Source.composited && Source.target && Source.target <= Targets.size(), "layer selector target");
                        TextureSlots[Sources[I].instance] = Targets[Source.target - 1].Slot;
                    }
                }
                Selectors = ImageSelectors.Get(TextureSlots, ReuseSelectors, [&](const auto& Slots) {
                    const uint64 Bytes = uint64(Slots.size()) * sizeof(uint32);
                    auto Allocation = RHI::Malloc(Bytes, 16, RHI::EMemoryType::CPUWrite);
                    Check(Allocation.Cpu && Allocation.Gpu, "allocate persistent texture selectors");
                    std::memcpy(Allocation.Cpu, Slots.data(), size_t(Bytes));
                    SelectorBytes = Bytes;
                    return Allocation;
                }, [](const auto& Buffer) { RHI::Retire(Buffer); });
                Check(Selectors != 0, "upload texture selectors");
            }
            else if (BatchTextures)
            {
                ImageSelectors.Clear([](const auto& Buffer) { RHI::Retire(Buffer); });
            }
            // Unbatched, instances opaque ones drawn after them hide in part come as RUIN_ITEM_TRIMMED items, each
            // drawn scissored to a rectangle of it that shows (a page's background around a panel, not under it).
            const auto PassItems = BatchTextures ? ruin_core_pass_items_bindless : ruin_core_pass_items_trimmed;

            // A page in a world has its root pass drawn there instead (RuinWorldPanel.h), after its layers here.
            const size_t Last = RHI::IsValid(Root) ? 0 : 1;
            for (size_t T = Targets.size() + 1; T-- > Last;)
            {
                const bool bRoot = T == 0;
                const RHI::FTextureH Target = bRoot ? Root : Targets[T - 1].Texture;
                const EFormat Format = bRoot ? RootFormat : EFormat::RGBA8_UNORM;
                const uint32 Width = bRoot ? RootWidth : Targets[T - 1].Width;
                const uint32 Height = bRoot ? RootHeight : Targets[T - 1].Height;
                const RHI::FPipelineH Pipeline = Paint.For(Format);

                bool bOpen = false;
                // Over the engine's frame, the root is loaded; else, as every layer, cleared to transparent. The
                // page's canvas color, when it has one, is an instance of pass 0.
                RHI::ELoadOp Load = (bRoot && bOverlay) ? RHI::ELoadOp::Load : RHI::ELoadOp::Clear;
                const float* Clear = nullptr;
                RHI::FRect Scissor { 0, (int)Width, 0, (int)Height };
                GPUPtr Globals = 0;

                auto Open = [&]
                {
                    if (!bOpen)
                    {
                        BeginPass(CL, Target, Width, Height, Load, Clear);
                        RHI::CmdSetScissor(CL, Scissor);
                        RHI::CmdSetPipeline(CL, Pipeline);
                        Load = RHI::ELoadOp::Load;
                        bOpen = true;
                    }
                };
                auto Close = [&]
                {
                    if (bOpen)
                    {
                        RHI::CmdEndRenderPass(CL);
                        bOpen = false;
                    }
                };
                auto Args = [&](uint32 Layer, uint32 MaskLayer, uint32 Picture = UINT32_MAX)
                {
                    return PaintRoots.Get(MakeArgs(Globals, Layer, MaskLayer, Picture),
                                          [](const FRuinArgs& RootArgs) { return RHI::CopyTransient(RootArgs); });
                };
                // The root is cleared even with nothing on it.
                if (bRoot)
                {
                    Open();
                }

                for (uint32 P = PassCount; P-- > 0;)
                {
                    RuinPass Pass;
                    CheckStatus(ruin_core_pass(Core, P, &Pass), "read a pass");
                    // A backdrop's passes (composited 2) are drawn by its item.
                    const bool bDrawn = P == 0 ? bRoot : (!bRoot && Pass.composited == 1 && Pass.target == T);
                    if (!bDrawn)
                    {
                        continue;
                    }
                    Globals = GlobalsOf(Pass);
                    Scissor = bRoot ? RHI::FRect{ 0, (int)Width, 0, (int)Height } : ScissorOf(Pass);
                    // Opened now, not at its first draw: a pass with only a canvas in it still clears its target.
                    if (bOpen)
                    {
                        RHI::CmdSetScissor(CL, Scissor);
                    }
                    Open();

                    size_t ItemCount = 0;
                    const RuinPassItem* View = PassItems(Core, P, &ItemCount);
                    // Backdrop replay calls the same scratch-array getter. Own the outer
                    // list so nested reads cannot invalidate the remaining items.
                    const std::vector<RuinPassItem> Items(View, View + ItemCount);
                    size_t TrimCount = 0;
                    const RuinTrim* TrimView = BatchTextures ? nullptr : ruin_core_pass_trims(Core, P, &TrimCount);
                    const std::vector<RuinTrim> Trims(TrimView, TrimView + TrimCount);
                    for (size_t I = 0; I < ItemCount; ++I)
                    {
                        // Keep the item independent of nested backdrop replay.
                        const RuinPassItem Item = Items[I];
                        switch (Item.kind)
                        {
                        case RUIN_ITEM_INSTANCES:
                        {
                            if (Item.end > Item.first)
                            {
                                Open();
                                RHI::CmdDraw(CL, Args(Empty.Slot, Empty.Slot), 4, Item.end - Item.first, 0, Item.first);
                            }
                            break;
                        }
                        case RUIN_ITEM_TRIMMED:
                        {
                            // A rectangle of the instance that shows, in the pass' target texels, within its scissor.
                            const RuinTrim& Trim = Trims[Item.index];
                            const RHI::FRect Part {
                                std::max((int)Trim.origin[0], Scissor.MinX),
                                std::min((int)(Trim.origin[0] + Trim.size[0]), Scissor.MaxX),
                                std::max((int)Trim.origin[1], Scissor.MinY),
                                std::min((int)(Trim.origin[1] + Trim.size[1]), Scissor.MaxY) };
                            if (Part.MinX < Part.MaxX && Part.MinY < Part.MaxY)
                            {
                                Open();
                                RHI::CmdSetScissor(CL, Part);
                                RHI::CmdDraw(CL, Args(Empty.Slot, Empty.Slot), 4, 1, 0, Item.first);
                                RHI::CmdSetScissor(CL, Scissor);
                            }
                            break;
                        }
                        case RUIN_ITEM_IMAGE:
                        {
                            Open();
                            RHI::CmdDraw(CL, Args(Empty.Slot, Empty.Slot, PictureSlot(Item.texture)), 4, Item.end - Item.first, 0, Item.first);
                            ++TextureDraws;
                            break;
                        }
                        case RUIN_ITEM_LAYER:
                        {
                            uint32 Layer = 0;
                            if (PassTexture(Core, Item.pass, Layer))
                            {
                                Open();
                                RHI::CmdDraw(CL, Args(Layer, Empty.Slot), 4, 1, 0, Item.first);
                            }
                            break;
                        }
                        case RUIN_ITEM_MASKED:
                        {
                            uint32 Layer = 0;
                            if (PassTexture(Core, Item.pass, Layer))
                            {
                                uint32 Mask = Empty.Slot;
                                PassTexture(Core, Item.mask_pass, Mask);
                                Open();
                                RHI::CmdDraw(CL, Args(Layer, Mask), 4, 1, 0, Item.first);
                            }
                            break;
                        }
                        case RUIN_ITEM_HOST:
                        {
                            RuinHostPlace Place;
                            CheckStatus(ruin_core_host_place(Core, P, Item.index, &Place), "place a canvas");
                            if (Host && Place.visible)
                            {
                                // The host's render pass goes between Ruin's.
                                Close();
                                Host(User, CL, Target, Format, Place);
                            }
                            break;
                        }
                        case RUIN_ITEM_BACKDROP:
                        {
                            // All that's drawn under it so far (the engine's frame too) is copied out of the target,
                            // filtered by the backdrop's passes, and the target opened again over what it holds.
                            Open();
                            Close();
                            RuinBackdropCopy Copy;
                            CheckStatus(ruin_core_backdrop_copy(Core, P, Item.index, &Copy), "read a backdrop's copy");
                            RuinPass Into;
                            CheckStatus(ruin_core_pass(Core, Copy.pass, &Into), "read a backdrop's pass");
                            if (Into.target != 0 && Into.target <= Targets.size())
                            {
                                const FTexture& Dest = Targets[Into.target - 1];
                                RHI::Barriers::SceneToTransfer(CL);
                                if (!Copy.covers)
                                {
                                    const float Zero[4] = { 0, 0, 0, 0 };
                                    RHI::CmdClearTexture(CL, Dest.Texture, Zero);
                                    RHI::Barriers::TransferToTransfer(CL);
                                }
                                // A target that can't be copied from shows nothing under the glass.
                                const bool bCopies = EnumHasAnyFlags(RHI::GetTextureDesc(Target).Usage,
                                                                     RHI::EImageUsageFlags::TransferSrc);
                                if (bCopies && Copy.src[2] > 0 && Copy.src[3] > 0)
                                {
                                    RHI::FTextureSlice From, To;
                                    From.Offset = FUIntVector3(Copy.src[0], Copy.src[1], 0);
                                    From.Extent = FUIntVector3(Copy.src[2], Copy.src[3], 1);
                                    To.Offset = FUIntVector3(Copy.dst[0], Copy.dst[1], 0);
                                    To.Extent = From.Extent;
                                    RHI::CmdCopyTexture(CL, Target, From, Dest.Texture, To);
                                }
                                RHI::Barriers::TransferToShaders(CL);
                                for (uint32 Q = Copy.first_pass; Q < Copy.end_pass; ++Q)
                                {
                                    DrawLate(CL, Core, Q);
                                }
                            }
                            break;
                        }
                        case RUIN_ITEM_EFFECT:
                        {
                            RuinEffectPlace Place {};
                            CheckStatus(ruin_core_effect_place(Core, P, Item.index, &Place), "place an effect");
                            // Bound the scissor to this target too, including a root resized since preparation.
                            const uint32 X = std::min(Place.scissor[0], Width);
                            const uint32 Y = std::min(Place.scissor[1], Height);
                            const uint32 W = std::min(Place.scissor[2], Width - X);
                            const uint32 H = std::min(Place.scissor[3], Height - Y);
                            if (Place.visible && Place.end > Place.first && W && H)
                            {
                                Open();
                                RHI::CmdSetPipeline(CL, Effects.For(Format));
                                RHI::CmdSetScissor(CL, RHI::FRect{ (int)X, (int)(X + W), (int)Y, (int)(Y + H) });
                                const FRuinFxArgs A { Buffers[RUIN_BUFFER_EFFECTS].Gpu,
                                    Buffers[RUIN_BUFFER_EFFECT_GLOBALS].Gpu + Place.globals_offset };
                                const auto Address = EffectRoots.Get(A, [](const FRuinFxArgs& RootArgs) { return RHI::CopyTransient(RootArgs); });
                                RHI::CmdDraw(CL, Address, RUIN_FX_VERTICES_PER_INSTANCE, Place.end - Place.first, 0, Place.first);
                                // Following text/instances must recover the paint topology, bindings and scissor.
                                RHI::CmdSetPipeline(CL, Pipeline);
                                RHI::CmdSetScissor(CL, Scissor);
                                if (bRoot) ++RootEffects; else ++LayerEffects;
                            }
                            break;
                        }
                        default:
                            Check(false, "unknown Ruin pass item");
                        }
                    }
                }
                Close();
                // Layers are finished before what composites them reads them.
                RHI::Barriers::RasterToRead(CL);
            }
        }

    protected:
        // What a draw of a pass reads: Ruin's buffers, and the textures its shader looks in.
        FRuinArgs MakeArgs(GPUPtr Globals, uint32 Layer, uint32 MaskLayer, uint32 Picture = UINT32_MAX) const
        {
            FRuinArgs A;
            A.Instances = Buffers[RUIN_BUFFER_INSTANCES].Gpu;
            A.Colors = Buffers[RUIN_BUFFER_COLORS].Gpu;
            A.Colds = Buffers[RUIN_BUFFER_COLDS].Gpu;
            A.Clips = Buffers[RUIN_BUFFER_CLIPS].Gpu;
            A.Stops = Buffers[RUIN_BUFFER_STOPS].Gpu;
            A.Xforms = Buffers[RUIN_BUFFER_XFORMS].Gpu;
            A.Globals = Globals;
            A.Selectors = Selectors;
            A.Atlas = Atlas.Slot;
            A.Images = Images.Slot;
            A.Picture = Picture == UINT32_MAX ? Empty.Slot : Picture;
            A.Layer = Layer;
            A.MaskLayer = MaskLayer;
            return A;
        }

        GPUPtr GlobalsOf(const RuinPass& Pass) const
        {
            return Buffers[RUIN_BUFFER_GLOBALS].Gpu + Pass.globals_offset;
        }

        // The heap slot of the texture that a composited pass was drawn into, when it has one.
        bool PassTexture(RuinCore* Core, uint32 Pass, uint32& Slot) const
        {
            if (Pass == RUIN_NO_PASS)
            {
                return false;
            }
            RuinPass Child;
            CheckStatus(ruin_core_pass(Core, Pass, &Child), "read a pass");
            if (!Child.composited || Child.target == 0 || Child.target > Targets.size())
            {
                return false;
            }
            Slot = Targets[Child.target - 1].Slot;
            return true;
        }

        // A backdrop's passes: each a render pass of its own into its own texture, cleared, drawing the passes before it
        // (the copy first). They're drawn whole, in the middle of another pass' items.
        void DrawLate(RHI::FCmdListH CL, RuinCore* Core, uint32 Q)
        {
            RuinPass Late;
            CheckStatus(ruin_core_pass(Core, Q, &Late), "read a backdrop's pass");
            if (Late.target == 0 || Late.target > Targets.size())
            {
                return;
            }
            const FTexture& Into = Targets[Late.target - 1];
            BeginPass(CL, Into.Texture, Into.Width, Into.Height, RHI::ELoadOp::Clear, nullptr);
            RHI::CmdSetScissor(CL, ScissorOf(Late));
            RHI::CmdSetPipeline(CL, Paint.For(EFormat::RGBA8_UNORM));
            auto Args = [&](uint32 Layer, uint32 Mask)
            {
                return PaintRoots.Get(MakeArgs(GlobalsOf(Late), Layer, Mask),
                                      [](const FRuinArgs& RootArgs) { return RHI::CopyTransient(RootArgs); });
            };
            size_t LateCount = 0;
            const RuinPassItem* LateItems = BatchTextures ? ruin_core_pass_items_bindless(Core, Q, &LateCount)
                                                          : ruin_core_pass_items(Core, Q, &LateCount);
            for (size_t I = 0; I < LateCount; ++I)
            {
                const RuinPassItem& Item = LateItems[I];
                uint32 Layer = 0;
                uint32 Mask = Empty.Slot;
                if (Item.kind == RUIN_ITEM_INSTANCES && Item.end > Item.first)
                {
                    RHI::CmdDraw(CL, Args(Empty.Slot, Mask), 4, Item.end - Item.first, 0, Item.first);
                }
                else if (Item.kind == RUIN_ITEM_LAYER && PassTexture(Core, Item.pass, Layer))
                {
                    RHI::CmdDraw(CL, Args(Layer, Mask), 4, 1, 0, Item.first);
                }
                else if (Item.kind == RUIN_ITEM_MASKED && PassTexture(Core, Item.pass, Layer))
                {
                    PassTexture(Core, Item.mask_pass, Mask);
                    RHI::CmdDraw(CL, Args(Layer, Mask), 4, 1, 0, Item.first);
                }
            }
            RHI::CmdEndRenderPass(CL);
            RHI::Barriers::RasterToRead(CL);
        }

        // Where in its target a pass draws.
        static RHI::FRect ScissorOf(const RuinPass& Pass)
        {
            return RHI::FRect{ (int)Pass.offset[0], (int)(Pass.offset[0] + Pass.size[0]),
                               (int)Pass.offset[1], (int)(Pass.offset[1] + Pass.size[1]) };
        }

        static constexpr uint64 kTransientLimit = 4u << 20;
        RuinLumina::DrawRoots<FRuinArgs> PaintRoots;
        RuinLumina::DrawRoots<FRuinFxArgs> EffectRoots;
        RuinLumina::ImageSelectors<RHI::FGPUAllocation> ImageSelectors;
        std::vector<uint32> TextureSlots;
        GPUPtr Selectors = 0;

        RHI::FGPUAllocation   Buffers[RUIN_BUFFER_COUNT] = {};
        FTexture              Atlas;
        FTexture              Images;
        FTexture              Empty;
        std::vector<FTexture> Targets;
    };
}
