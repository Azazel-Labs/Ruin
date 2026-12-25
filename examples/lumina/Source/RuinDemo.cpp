// Ruin in Lumina: an HTML/CSS page laid out and animated by Ruin, drawn by Lumina's renderer.
//
// Ruin's C API (ruin.h) hands a backend draw data: nine buffers of records, a mask atlas, an image atlas, layer
// targets and a list of passes. This host is that backend, written against Lumina's RHI: the buffers are RHI::Malloc
// memory reached by device address, the textures sit in Lumina's bindless heap, and every draw takes one root block
// (FRuinArgs) naming them. Paint and effects use Ruin's shared math with RuinPaint.slang/RuinFx.slang bindings.
// Lumina's own drawing goes under the page (a backdrop and a spinning triangle) and inside it (the page's
// <canvas>), between Ruin's passes.
//
//   RuinDemo-Editor-Development.exe            the window
//   RuinDemo-Editor-Development.exe -selftest  renders two fixed times offscreen, compares with Ruin's CPU
//                                               renderer, writes ruin-gpu.ppm, ruin-cpu.ppm and ruin-shot.ppm,
//                                               and exits non-zero if they differ

#include "Core/Application/ApplicationGlobalState.h"
#include "Core/CommandLine/CommandLine.h"
#include "Core/Templates/LuminaTemplate.h"
#include "Core/Windows/Window.h"
#include "Core/Windows/WindowInput.h"
#include "Core/Windows/WindowTypes.h"
#include "Log/Log.h"
#include "Memory/Memory.h"
#include "Renderer/RHI.h"
#include "Renderer/RHICore.h"
#include "Renderer/SwapchainTarget.h"
#include "Renderer/ShaderCompiler.h"
#include "TaskSystem/TaskSystem.h"

#include <ruin.h>
#include "SceneReference.h"
#include "CustomEffect.h"
#include "DrawRoots.h"
#include "ImageSelectors.h"
#include "DemoPage.h"
#include <memory>

#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cwchar>
#include <fstream>
#include <sstream>
#include <string>
#include <vector>
#include <unordered_map>

#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <Windows.h>

using namespace Lumina;
using RHI::GPUPtr;

namespace
{
    using FRuinArgs = RuinLumina::PaintArgs;
    using FRuinFxArgs = RuinLumina::EffectArgs;

    // Lumina's own content: a backdrop quad (Mode 0) and a spinning triangle (Mode 1).
    struct FSceneArgs
    {
        float  Time   = 0.0f;
        float  Aspect = 1.0f;
        uint32 Mode   = 0;
        float  AA     = 1.0f;
        float  Width  = 1.0f;
        float  Height = 1.0f;
        float  Pad0   = 0.0f;
        float  Pad1   = 0.0f;
    };
    static_assert(sizeof(FSceneArgs) == 32, "FSceneArgs matches Scene.slang");



    void Check(bool bOk, const char* What)
    {
        if (!bOk)
        {
            const RuinStr Error = ruin_last_error();
            std::fprintf(stderr, "FAILED: %s: %.*s\n", What, (int)Error.len, Error.ptr ? Error.ptr : "");
            std::exit(1);
        }
    }

    void CheckStatus(RuinStatus Status, const char* What)
    {
        Check(Status == RUIN_OK, What);
    }

    std::string ExeDirectory()
    {
        char Path[MAX_PATH] = {};
        const DWORD Length = GetModuleFileNameA(nullptr, Path, MAX_PATH);
        std::string Dir(Path, Length);
        const size_t Slash = Dir.find_last_of("\\/");
        return Slash == std::string::npos ? std::string(".") : Dir.substr(0, Slash);
    }

    std::string ReadText(const std::string& Path)
    {
        std::ifstream File(Path, std::ios::binary);
        std::stringstream Text;
        Text << File.rdbuf();
        return Text.str();
    }

    TVector<uint32> CompileSpirv(const std::string& Source, const char* EntryPoint, const char* DebugName)
    {
        TVector<uint32> Spirv;

        FShaderCompileOptions Options;
        Options.DebugName = DebugName;
        Options.EntryPoint = EntryPoint;
        Options.bGenerateReflectionData = false;

        Global::GShaderCompiler->CompilerShaderRaw(FString(Source.c_str()), Options,
            [&Spirv](FShaderHeader Header) { Spirv = Move(Header.Binaries); });
        Global::GShaderCompiler->Flush();

        if (Spirv.IsEmpty())
        {
            std::fprintf(stderr, "Failed to compile '%s'.\n", DebugName);
        }
        return Spirv;
    }

    RHI::FShaderSource ShaderSource(const TVector<uint32>& Spirv, const char* EntryPoint)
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
            VertexEntry = Vertex;
            FragmentEntry = Fragment;
            bBlend = bPremultipliedBlend;
            Topology = InTopology;
            DebugName = Name;
            const std::string VertexName = std::string(Name) + ".Vertex";
            const std::string FragmentName = std::string(Name) + ".Fragment";
            VertexSpirv = CompileSpirv(Source, Vertex, VertexName.c_str());
            FragmentSpirv = CompileSpirv(Source, Fragment, FragmentName.c_str());
            return !VertexSpirv.IsEmpty() && !FragmentSpirv.IsEmpty();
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

    void BeginPass(RHI::FCmdListH CL, RHI::FTextureH Target, uint32 Width, uint32 Height, RHI::ELoadOp Load,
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

    // Lumina's own drawing, in a rectangle of a target: what a game would render.
    class FScene
    {
    public:
        FPipelineSet Pipelines;
        bool Antialias = true;
        float AAWidth = 1.0f;

        // Draws inside an open render pass: the backdrop, then the triangle.
        void Draw(RHI::FCmdListH CL, EFormat Format, float Time, const RHI::FRect& Viewport,
                  const RHI::FRect& Scissor, bool bTriangle)
        {
            RHI::CmdSetViewport(CL, Viewport);
            RHI::CmdSetScissor(CL, Scissor);
            RHI::CmdSetPipeline(CL, Pipelines.For(Format));
            const float Width = float(std::max(Viewport.MaxX - Viewport.MinX, 1));
            const float Height = float(std::max(Viewport.MaxY - Viewport.MinY, 1));
            const float Aspect = Width / Height;
            RHI::CmdDraw(CL, RHI::CopyTransient(FSceneArgs{ Time, Aspect, 0, AAWidth, Width, Height }), 4, 1, 0, 0);
            if (bTriangle)
            {
                RHI::CmdDraw(CL, RHI::CopyTransient(FSceneArgs{ Time, Aspect, Antialias ? 2u : 1u, AAWidth, Width, Height }), Antialias ? 4 : 3, 1, 0, 0);
            }
        }
    };

    // A second front end on the same document: plain C ABI calls, with the markup panel left intact.
    void BuildToolControls(RuinUi* UI, void* Data)
    {
        FScene& Scene = *static_cast<FScene*>(Data);
        ruin_ui_text(UI, RuinStr{ "Host triangle drawing", RUIN_NUL });
        ruin_ui_checkbox(UI, RuinStr{ "Antialias edges", RUIN_NUL }, &Scene.Antialias);
        ruin_ui_slider(UI, RuinStr{ "AA width (pixels)", RUIN_NUL }, &Scene.AAWidth, 0.5f, 2.0f);
        ruin_ui_text(UI, RuinStr{ "Markup and immediate UI share this page.", RUIN_NUL });
    }

    void BuildTools(RuinUi* UI, void* Data)
    {
        ruin_ui_panel(UI, RuinStr{ "Drawing controls", RUIN_NUL }, BuildToolControls, Data);
    }

    struct FTexture
    {
        RHI::FTextureH Texture;
        uint32         Slot   = 0;
        uint32         Width  = 0;
        uint32         Height = 0;
        uint32         Layers = 0; // of an array, 0 for a texture alone
    };

    FTexture MakeTexture(uint32 Width, uint32 Height, EFormat Format, RHI::EImageUsageFlags Usage, const char* Name,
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

    void FreeTexture(FTexture& Texture)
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
            // ruin_core_set_blocks wasn't called; an engine that reads BC formats keeps such files compressed.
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

        // Step 4: the targets from the last to the first, then the root. `bOverlay` keeps what the root has (the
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
            GPUPtr Selectors = 0;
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
            // A backdrop's passes are drawn whole, in the middle of another pass' items.
            const auto LatePassItems = BatchTextures ? ruin_core_pass_items_bindless : ruin_core_pass_items;

            for (size_t T = Targets.size() + 1; T-- > 0;)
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
                    return PaintRoots.Get(A, [](const FRuinArgs& RootArgs) { return RHI::CopyTransient(RootArgs); });
                };
                auto PassTexture = [&](uint32 Pass, uint32& Slot) -> bool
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
                };

                // A backdrop's passes: each a render pass of its own into its own texture, cleared, drawing the
                // passes before it (the copy first).
                auto DrawLate = [&](uint32 Q)
                {
                    RuinPass Late;
                    CheckStatus(ruin_core_pass(Core, Q, &Late), "read a backdrop's pass");
                    if (Late.target == 0 || Late.target > Targets.size())
                    {
                        return;
                    }
                    const FTexture& Into = Targets[Late.target - 1];
                    BeginPass(CL, Into.Texture, Into.Width, Into.Height, RHI::ELoadOp::Clear, nullptr);
                    RHI::CmdSetScissor(CL, RHI::FRect{ (int)Late.offset[0], (int)(Late.offset[0] + Late.size[0]),
                                                       (int)Late.offset[1], (int)(Late.offset[1] + Late.size[1]) });
                    RHI::CmdSetPipeline(CL, Paint.For(EFormat::RGBA8_UNORM));
                    const GPUPtr Was = Globals;
                    Globals = Buffers[RUIN_BUFFER_GLOBALS].Gpu + Late.globals_offset;
                    size_t LateCount = 0;
                    const RuinPassItem* LateItems = LatePassItems(Core, Q, &LateCount);
                    for (size_t I = 0; I < LateCount; ++I)
                    {
                        const RuinPassItem& Item = LateItems[I];
                        uint32 Layer = 0;
                        if (Item.kind == RUIN_ITEM_INSTANCES && Item.end > Item.first)
                        {
                            RHI::CmdDraw(CL, Args(Empty.Slot, Empty.Slot), 4, Item.end - Item.first, 0, Item.first);
                        }
                        else if (Item.kind == RUIN_ITEM_LAYER && PassTexture(Item.pass, Layer))
                        {
                            RHI::CmdDraw(CL, Args(Layer, Empty.Slot), 4, 1, 0, Item.first);
                        }
                    }
                    Globals = Was;
                    RHI::CmdEndRenderPass(CL);
                    RHI::Barriers::RasterToRead(CL);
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
                    Globals = Buffers[RUIN_BUFFER_GLOBALS].Gpu + Pass.globals_offset;
                    Scissor = bRoot ? RHI::FRect{ 0, (int)Width, 0, (int)Height }
                                    : RHI::FRect{ (int)Pass.offset[0], (int)(Pass.offset[0] + Pass.size[0]),
                                                  (int)Pass.offset[1], (int)(Pass.offset[1] + Pass.size[1]) };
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
                            if (PassTexture(Item.pass, Layer))
                            {
                                Open();
                                RHI::CmdDraw(CL, Args(Layer, Empty.Slot), 4, 1, 0, Item.first);
                            }
                            break;
                        }
                        case RUIN_ITEM_MASKED:
                        {
                            uint32 Layer = 0;
                            if (PassTexture(Item.pass, Layer))
                            {
                                uint32 Mask = Empty.Slot;
                                PassTexture(Item.mask_pass, Mask);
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
                                    DrawLate(Q);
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

    private:
        static constexpr uint64 kTransientLimit = 4u << 20;
        RuinLumina::DrawRoots<FRuinArgs> PaintRoots;
        RuinLumina::DrawRoots<FRuinFxArgs> EffectRoots;
        RuinLumina::ImageSelectors<RHI::FGPUAllocation> ImageSelectors;
        std::vector<uint32> TextureSlots;

        RHI::FGPUAllocation   Buffers[RUIN_BUFFER_COUNT] = {};
        FTexture              Atlas;
        FTexture              Images;
        FTexture              Empty;
        std::vector<FTexture> Targets;
    };

#if RUIN_DEVELOPMENT_INSPECTOR
    // The overlay uses exactly the same C draw contract, with independent GPU resources.
    // Its borrowed document is fetched only while recording; never retain it across input.
    class FInspectorOverlay
    {
        std::unique_ptr<FRuinBackend> Backend;
        RuinCore* Core = nullptr;
    public:
        void Close()
        {
            if (Backend) Backend->Shutdown();
            Backend.reset();
            ruin_core_free(Core);
            Core = nullptr;
        }
        void Update(RHI::FCmdListH CL, RuinDocument* Owner, const std::string& PaintSource, const std::string& FxSource)
        {
            RuinDocument* Overlay = ruin_document_inspector(Owner);
            if (!Overlay) { Close(); return; }
            if (!Backend)
            {
                Backend = std::make_unique<FRuinBackend>();
                Check(Backend->Paint.Compile(PaintSource, "vs", "fs", "InspectorPaint", true), "compile inspector paint");
                Check(Backend->Effects.Compile(FxSource, "vs", "fs", "InspectorFx", true, RHI::ETopology::TriangleList), "compile inspector effects");
                Core = ruin_core_new(2048);
                Check(Core != nullptr, "create inspector render core");
            }
            CheckStatus(ruin_core_update(Core, Overlay), "prepare inspector");
            Backend->Upload(CL, Core);
        }
        void Draw(RHI::FCmdListH CL, RuinDocument* Owner, RHI::FTextureH Target, EFormat Format, uint32 Width, uint32 Height)
        {
            if (Backend)
                Backend->Draw(CL, Core, ruin_document_inspector(Owner), Target, Format, Width, Height, true, nullptr, nullptr);
        }
    };
#endif

    // What a frame's canvas drawing needs.
    struct FHostContext
    {
        FScene* Scene = nullptr;
        float   Time  = 0.0f;
    };

    void DrawCanvas(void* User, RHI::FCmdListH CL, RHI::FTextureH Target, EFormat Format, const RuinHostPlace& Place)
    {
        const FHostContext& Context = *static_cast<const FHostContext*>(User);
        const RHI::FTextureDesc Desc = RHI::GetTextureDesc(Target);
        BeginPass(CL, Target, Desc.Dimension.x, Desc.Dimension.y, RHI::ELoadOp::Load, nullptr);
        const RHI::FRect Viewport { (int)Place.rect[0], (int)(Place.rect[0] + Place.rect[2]),
                                    (int)Place.rect[1], (int)(Place.rect[1] + Place.rect[3]) };
        const RHI::FRect Scissor { (int)Place.scissor[0], (int)(Place.scissor[0] + Place.scissor[2]),
                                   (int)Place.scissor[1], (int)(Place.scissor[1] + Place.scissor[3]) };
        Context.Scene->Draw(CL, Format, Context.Time * 1.5f, Viewport, Scissor, true);
        RHI::CmdEndRenderPass(CL);
    }

    size_t EncodeUtf8(uint32 C, char Out[4])
    {
        if (C < 0x80) { Out[0] = (char)C; return 1; }
        if (C < 0x800) { Out[0] = (char)(0xC0 | (C >> 6)); Out[1] = (char)(0x80 | (C & 0x3F)); return 2; }
        if (C < 0x10000)
        {
            Out[0] = (char)(0xE0 | (C >> 12)); Out[1] = (char)(0x80 | ((C >> 6) & 0x3F)); Out[2] = (char)(0x80 | (C & 0x3F));
            return 3;
        }
        Out[0] = (char)(0xF0 | (C >> 18)); Out[1] = (char)(0x80 | ((C >> 12) & 0x3F));
        Out[2] = (char)(0x80 | ((C >> 6) & 0x3F)); Out[3] = (char)(0x80 | (C & 0x3F));
        return 4;
    }

    // This thread's GLFW window: GLFW lives inside Lumina's runtime DLL, so the host finds the HWND itself.
    HWND ThreadWindow()
    {
        HWND Found = nullptr;
        EnumThreadWindows(GetCurrentThreadId(), [](HWND Window, LPARAM Out) -> BOOL
        {
            wchar_t Class[16] = {};
            GetClassNameW(Window, Class, 16);
            if (std::wcscmp(Class, L"GLFW30") != 0)
            {
                return TRUE;
            }
            *reinterpret_cast<HWND*>(Out) = Window;
            return FALSE;
        }, reinterpret_cast<LPARAM>(&Found));
        return Found;
    }

    // The screen's density from the monitor the window is on (its EDID), as Ruin's own window measures it.
    void SetScreenDensity(RuinDocument* Doc)
    {
        uint32 Measured = RUIN_DENSITY_UNKNOWN;
        const float PerInch = ruin_screen_density_for_window(ThreadWindow(), &Measured);
        if (Measured == RUIN_DENSITY_MEASURED)
        {
            CheckStatus(ruin_document_set_screen_density(Doc, PerInch, RUIN_DENSITY_MEASURED), "set the density");
        }
        uint32 Source = 0;
        const float Density = ruin_document_screen_density(Doc, &Source);
        std::printf("screen: %.1f CSS px per inch (%s), a drag starts at %.1f px\n", Density,
                    Source == RUIN_DENSITY_MEASURED ? "measured" : Source == RUIN_DENSITY_GUESSED ? "guessed" : "unknown",
                    ruin_document_inches(Doc, 1.0f / 24.0f));
    }

    void WritePpm(const char* Name, const uint8* Rgba, uint32 Width, uint32 Height)
    {
        FILE* File = std::fopen(Name, "wb");
        if (!File)
        {
            return;
        }
        std::fprintf(File, "P6\n%u %u\n255\n", Width, Height);
        for (size_t I = 0; I < size_t(Width) * Height; ++I)
        {
            std::fwrite(Rgba + I * 4, 1, 3, File);
        }
        std::fclose(File);
    }

    // The GPU frame (premultiplied) against Ruin's CPU renderer (straight alpha), as Ruin's own C example checks.
    bool CompareWithCpu(RuinDocument* Doc, const uint8* Ours, uint32 Width, uint32 Height, const char* CpuFile = "ruin-cpu.ppm")
    {
        RuinImage Reference {};
        CheckStatus(ruin_document_render_cpu_over(Doc, 0xff000000u, &Reference), "render on the CPU over black");
        if (Reference.width != Width || Reference.height != Height)
        {
            std::fprintf(stderr, "FAILED: the CPU frame is %ux%u, the GPU's %ux%u\n", Reference.width, Reference.height,
                         Width, Height);
            ruin_image_free(&Reference);
            return false;
        }
        std::vector<uint8> Premultiplied(size_t(Width) * Height * 4);
        unsigned Worst = 0;
        unsigned Off = 0;
        for (size_t I = 0; I < size_t(Width) * Height; ++I)
        {
            const uint8* Ref = Reference.pixels + I * 4;
            const uint8* Gpu = Ours + I * 4;
            unsigned Pixel = 0;
            for (int K = 0; K < 4; ++K)
            {
                const int Want = K < 3 ? (Ref[K] * Ref[3] + 127) / 255 : Ref[3];
                Premultiplied[I * 4 + K] = (uint8)Want;
                const unsigned D = (unsigned)std::abs(Want - (int)Gpu[K]);
                Pixel = std::max(Pixel, D);
            }
            Worst = std::max(Worst, Pixel);
            Off += Pixel > 2 ? 1u : 0u;
        }
        WritePpm(CpuFile, Premultiplied.data(), Width, Height);
        ruin_image_free(&Reference);
        const bool bSame = Worst <= 24 && Off <= Width * Height / 500;
        std::printf("GPU against CPU: max difference %u, %u of %u pixels past 2: %s\n", Worst, Off, Width * Height,
                    bSame ? "match" : "DIFFER");
        return bSame;
    }

    // Input from Lumina's window to the page.
    void ConnectInput(FWindow& Window, RuinDocument* Doc, RuinNode Go, RuinNode Status, int& Presses)
    {
        (void)Window.OnMouseMove.AddLambda([Doc](FWindow*, const FMouseMoveInput& In)
        {
            ruin_document_pointer_move(Doc, In.X, In.Y);
        });
        (void)Window.OnMouseButton.AddLambda([Doc, Go, Status, &Presses](FWindow*, const FMouseButtonInput& In)
        {
            const int Index = (int)In.Button;
            const uint32 Button = Index == 1 ? RUIN_BUTTON_SECONDARY : Index == 2 ? RUIN_BUTTON_MIDDLE : RUIN_BUTTON_PRIMARY;
            const RuinResponse Response = In.bPressed ? ruin_document_pointer_down(Doc, In.X, In.Y, Button)
                                                       : ruin_document_pointer_up(Doc, In.X, In.Y, Button);
            if (Response.outcome == RUIN_OUTCOME_ACTIVATED && Response.node == Go)
            {
                ++Presses;
                const std::string Text = "Pressed " + std::to_string(Presses) + (Presses == 1 ? " time" : " times");
                ruin_document_set_text(Doc, Status, Text.c_str(), Text.size());
            }
        });
        (void)Window.OnScroll.AddLambda([Doc](FWindow*, const FMouseScrollInput& In)
        {
            // A wheel notch up is positive here and scrolls up; Ruin's dy is a browser's deltaY.
            ruin_document_wheel_lines(Doc, 0.0f, -In.Delta);
        });
        (void)Window.OnChar.AddLambda([Doc](FWindow*, uint32 Codepoint)
        {
            char Text[4];
            const size_t Length = EncodeUtf8(Codepoint, Text);
            ruin_document_text(Doc, Text, Length);
        });
        (void)Window.OnKey.AddLambda([Doc](FWindow*, const FKeyInput& In)
        {
            // Lumina's key codes are GLFW's. What a key types comes through OnChar.
            const RuinStr Name = ruin_key_name_glfw((int32_t)In.Key);
            if (!Name.len)
            {
                return;
            }
            const uint32 Mods = (In.bShift ? RUIN_MOD_SHIFT : 0u) | (In.bCtrl ? RUIN_MOD_CTRL : 0u) |
                                (In.bAlt ? RUIN_MOD_ALT : 0u) | (In.bSuper ? RUIN_MOD_META : 0u);
            ruin_document_key(Doc, Name.ptr, Name.len, "", 0, In.bPressed, In.bRepeat, Mods);
        });
    }

    struct FReadback
    {
        FTexture            Texture;
        RHI::FGPUAllocation Memory;
        uint32              Width  = 0;
        uint32              Height = 0;

        void Make(uint32 W, uint32 H, const char* Name)
        {
            Width = W;
            Height = H;
            Texture = MakeTexture(W, H, EFormat::RGBA8_UNORM,
                                  RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::ColorAttachment |
                                  RHI::EImageUsageFlags::TransferSrc, Name);
            Memory = RHI::Malloc(uint64(W) * H * 4, 256, RHI::EMemoryType::CPURead);
        }

        void Copy(RHI::FCmdListH CL)
        {
            RHI::Barriers::SceneToTransfer(CL);
            RHI::CmdCopyTextureToMemory(CL, Texture.Texture, RHI::FTextureSlice{}, Memory, 0);
            RHI::CmdBarrier(CL, RHI::EStageFlags::Transfer, RHI::EAccessFlags::TransferWrite,
                            RHI::EStageFlags::Host, RHI::EAccessFlags::HostRead);
        }

        void Free()
        {
            FreeTexture(Texture);
            if (Memory)
            {
                RHI::Retire(Memory);
            }
            Memory = {};
        }
    };

    int Run(FWindow& Window, RHI::FSwapchainTarget& Target, bool bSelfTest, bool bAutoClose, bool bUniformImages)
    {
        if (ruin_abi_version() != RUIN_ABI_VERSION)
        {
            std::fprintf(stderr, "FAILED: ruin.h is ABI %u, the library %u\n", RUIN_ABI_VERSION, ruin_abi_version());
            return 1;
        }
        const RuinStr Version = ruin_version();
        std::printf("Ruin %.*s in Lumina\n", (int)Version.len, Version.ptr);

        FScene Scene;
        FRuinBackend Ruin;
        // Ruin's paint math, then Lumina's bindings for it.
        const RuinStr PaintMath = ruin_shader_hlsl();
        const std::string PaintBindings = ReadText(ExeDirectory() + "/RuinPaint.slang");
        Ruin.BatchTextures = !bUniformImages && RHI::GetDeviceCaps().bNonUniformSampledImages;
        const std::string PaintSource = (Ruin.BatchTextures ? std::string("#define RUIN_BINDLESS_TEXTURES 1\n") : std::string()) + std::string(PaintMath.ptr, PaintMath.len) + "\n" + PaintBindings;
        if (PaintBindings.empty())
        {
            std::fprintf(stderr, "FAILED: RuinPaint.slang isn't beside the executable\n");
            return 1;
        }
        const std::string SceneSource = ReadText(ExeDirectory() + "/Scene.slang");
        const RuinStr FxMath = ruin_fx_shader_hlsl();
        const std::string FxBindings = ReadText(ExeDirectory() + "/RuinFx.slang");
        Check(!FxBindings.empty(), "RuinFx.slang must be beside the executable");
        const std::string FxSource = std::string(FxMath.ptr, FxMath.len) + "\n" + FxBindings;
        if (!Scene.Pipelines.Compile(SceneSource, "VSMain", "PSMain", "LuminaScene", true) ||
            !Ruin.Paint.Compile(PaintSource, "vs", "fs", "RuinPaint", true) ||
            !Ruin.Effects.Compile(FxSource, "vs", "fs", "RuinFx", true, RHI::ETopology::TriangleList))
        {
            return 1;
        }

        RuinDocument* Doc = ruin_document_from_html(RuinDemo::Page, RUIN_NUL);
        Check(Doc != nullptr, "make the document");
#if RUIN_DEVELOPMENT_INSPECTOR
        Check(ruin_inspector_available(), "build ruin-capi with --features inspector (or set RUIN_INSPECTOR=0 for shipping)");
        CheckStatus(ruin_document_enable_inspector(Doc, true), "enable Ctrl+Shift+W inspector");
        FInspectorOverlay Inspector;
        FReadback InspectorReadback;
#endif
        CheckStatus(CustomEffect::Register(Doc), "register the C++ orbit effect");
        CheckStatus(ruin_document_register_lightning(Doc, "lightning", RUIN_NUL), "register lightning");
        constexpr uint64 PreviewKey = 0x100000001ull;
        FTexture Preview = MakeTexture(128, 96, EFormat::RGBA8_UNORM,
            RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::ColorAttachment, "Engine preview");
        Ruin.TextureSources[PreviewKey] = Preview.Slot;
        CheckStatus(ruin_document_set_image_texture(Doc, {"engine://preview", RUIN_NUL}, 128, 96, PreviewKey, nullptr, 0),
            "register engine texture source");
        constexpr uint64 AlternateKey = 0x200000001ull;
        FTexture Alternate = MakeTexture(128, 96, EFormat::RGBA8_UNORM,
            RHI::EImageUsageFlags::Sampled | RHI::EImageUsageFlags::ColorAttachment, "Alternate engine preview");
        Ruin.TextureSources[AlternateKey] = Alternate.Slot;
        CheckStatus(ruin_document_set_image_texture(Doc, {"engine://alternate", RUIN_NUL}, 128, 96, AlternateKey, nullptr, 0),
            "register alternate engine texture");
        const uint8 Tile[] = {255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255};
        CheckStatus(ruin_document_set_image_rgba(Doc, "atlas://tile", RUIN_NUL, 2, 2, Tile), "register atlas image");
        const RuinNode HostEffect = ruin_document_element(Doc, "host-effect", RUIN_NUL);
        RuinCore* Core = ruin_core_new(8192);
        Check(Core != nullptr, "make the core");
        const RuinStr Problems = ruin_document_diagnostics(Doc);
        if (Problems.len)
        {
            std::printf("diagnostics:\n%.*s\n", (int)Problems.len, Problems.ptr);
        }
        const RuinNode Tools = ruin_document_element(Doc, "tools", RUIN_NUL);
        RuinIm* Immediate = ruin_im_new(Doc, Tools);
        Check(Immediate != nullptr, "mount immediate UI alongside markup");
        CheckStatus(ruin_document_set_theme(Doc, "editor", RUIN_NUL), "set component theme");
        const RuinNode Go = ruin_document_element(Doc, "go", RUIN_NUL);
        const RuinNode Status = ruin_document_element(Doc, "status", RUIN_NUL);
        int Presses = 0;
        ConnectInput(Window, Doc, Go, Status, Presses);

        const float Scale = std::max(Window.GetContentScale(), 1.0f);
        SetScreenDensity(Doc);

        FHostContext Host { &Scene, 0.0f };
        FReadback Compare;
        FReadback Uncached;
        FReadback Unbatched;
        FReadback Rebound, ReboundReference;
        FReadback Shot;
        FReadback Triangles[3];
        int Result = 0;
        bool bDone = false;
        const auto Start = std::chrono::steady_clock::now();

        bool WasFocused = Windowing::IsNativeWindowFocused(Window.GetWindow());
        for (uint32 Frame = 0, FrameSlot = 0; !Window.ShouldClose() && !bDone;
             ++Frame, FrameSlot = (FrameSlot + 1) % RHI::kFramesInFlight)
        {
            RHI::BeginFrame(FrameSlot);
            Window.ProcessMessages();
            const bool Focused = Windowing::IsNativeWindowFocused(Window.GetWindow());
            if (WasFocused && !Focused) ruin_document_blur(Doc);
            WasFocused = Focused;
            Target.Resize(Window.GetExtent());

            const RHI::FTextureH SwapImage = Target.Acquire();
            if (!RHI::IsValid(SwapImage))
            {
                continue;
            }
            const FUIntVector2 Extent = Target.GetExtent();

            // Deterministic times test both initial preparation and time-only effect uploads.
            const double Seconds = std::chrono::duration<double>(std::chrono::steady_clock::now() - Start).count();
            const double Time = bSelfTest ? (Frame < 4 ? 1.0 : 1.7) : Seconds;
            Host.Time = (float)Time;
            CheckStatus(ruin_document_set_time(Doc, Time), "set the time");
            CheckStatus(ruin_im_frame(Immediate, Doc, BuildTools, &Scene), "build immediate UI");
            CheckStatus(ruin_document_set_effect_input(Doc, HostEffect, {"orbit", RUIN_NUL}, {"radius", RUIN_NUL},
                RUIN_EFFECT_LENGTH, {Scene.AAWidth * 5.0f, 0}), "set typed effect radius");
            // The live demo never reads its GPU target back. Self-test supplies an independent CPU reference.
            if (bSelfTest)
            {
                // Rebind the same opaque keys to different live heap slots on the second
                // test frame; selector/root caches must not retain the old resolution.
                const bool Swap = Frame >= 4;
                Ruin.TextureSources[PreviewKey] = Swap ? Alternate.Slot : Preview.Slot;
                Ruin.TextureSources[AlternateKey] = Swap ? Preview.Slot : Alternate.Slot;
                const auto Reference = SceneReference::Render(128, 96, Host.Time + (Swap ? 1.0f : 0.0f), Scene.Antialias ? Scene.AAWidth : 0.0f);
                CheckStatus(ruin_document_set_image_texture(Doc, {"engine://preview", RUIN_NUL}, 128, 96, PreviewKey,
                    Reference.data(), Reference.size()), "set engine texture CPU reference");
                const auto Other = SceneReference::Render(128, 96, Host.Time + (Swap ? 0.0f : 1.0f), Scene.Antialias ? Scene.AAWidth : 0.0f);
                CheckStatus(ruin_document_set_image_texture(Doc, {"engine://alternate", RUIN_NUL}, 128, 96, AlternateKey,
                    Other.data(), Other.size()), "set alternate CPU reference");
            }
#if RUIN_DEVELOPMENT_INSPECTOR
            if (bSelfTest && (Frame == 1 || Frame == 2 || Frame == 3))
            {
                const bool Close = Frame == 2;
                const char* Key = Close ? "Escape" : "w";
                const uint32 Mods = Close ? 0 : RUIN_MOD_CTRL | RUIN_MOD_SHIFT;
                // It opens picking an element: the first Escape stops that, and the second closes it.
                for (int Press = Close ? 0 : 1; Press < 2; ++Press)
                {
                    Check(ruin_document_key(Doc, Key, RUIN_NUL, "", 0, true, false, Mods).taken, "inspector shortcut down");
                    Check(ruin_document_key(Doc, Key, RUIN_NUL, "", 0, false, false, 0).taken, "inspector shortcut up");
                }
                Check((ruin_document_inspector(Doc) == nullptr) == Close, "inspector open/close state");
            }
#endif
            const RuinDamage Damage = ruin_document_update(Doc, Extent.x, Extent.y, Scale);
            Check(Damage != RUIN_DAMAGE_ERROR, "update the document");
            CheckStatus(ruin_core_update(Core, Doc), "update the core");

            const RHI::FCmdListH CL = RHI::OpenCommandList();
            RHI::CmdSetTextureHeap(CL, RHI::GetGlobalHeap());
            const uint64 Uploaded = Ruin.Upload(CL, Core);
#if RUIN_DEVELOPMENT_INSPECTOR
            Inspector.Update(CL, Doc, PaintSource, FxSource);
#endif
            BeginPass(CL, Preview.Texture, 128, 96, RHI::ELoadOp::Clear, nullptr);
            const RHI::FRect PreviewRect {0, 128, 0, 96};
            Scene.Draw(CL, EFormat::RGBA8_UNORM, Host.Time, PreviewRect, PreviewRect, true);
            RHI::CmdEndRenderPass(CL);
            BeginPass(CL, Alternate.Texture, 128, 96, RHI::ELoadOp::Clear, nullptr);
            Scene.Draw(CL, EFormat::RGBA8_UNORM, Host.Time + 1.0f, PreviewRect, PreviewRect, true);
            RHI::CmdEndRenderPass(CL);
            RHI::Barriers::RasterToRaster(CL);
            if (Frame == 0)
            {
                std::printf("first frame: %u passes, %llu bytes uploaded\n", ruin_core_pass_count(Core),
                            (unsigned long long)Uploaded);
            }

            const bool bTestFrame = bSelfTest && (Frame == 3 || Frame == 4);
            RuinLumina::RootStats CachedRoots, UncachedRoots, UnbatchedRoots;
            uint64 SelectorBytes = 0;
            uint64 UncachedSelectorBytes = 0, RepeatedSelectorBytes = 0;
            if (bTestFrame)
            {
                size_t ImageBatches = 0, TextureBatches = 0;
                for (uint32 P = 0; P < ruin_core_pass_count(Core); ++P)
                {
                    size_t Count = 0;
                    ruin_core_pass_items_batched(Core, P, &Count);
                    ImageBatches += Count;
                    ruin_core_pass_items_bindless(Core, P, &Count);
                    TextureBatches += Count;
                }
                std::printf("Composite batching: %llu vs %llu image-only pass items\n",
                    (unsigned long long)TextureBatches, (unsigned long long)ImageBatches);
                Check(TextureBatches < ImageBatches, "composites reduce draws beyond image batching");
                // Ruin alone, as the contract draws it, for the comparison; then the whole frame, for a look.
                Compare.Free();
                Uncached.Free();
                Unbatched.Free();
                Rebound.Free();
                ReboundReference.Free();
                Shot.Free();
                Compare.Make(Extent.x, Extent.y, "Ruin compare");
                Uncached.Make(Extent.x, Extent.y, "Ruin uncached roots");
                Unbatched.Make(Extent.x, Extent.y, "Ruin unbatched images");
                Rebound.Make(Extent.x, Extent.y, "Ruin rebound selectors");
                ReboundReference.Make(Extent.x, Extent.y, "Ruin rebound unbatched reference");
                Shot.Make(Extent.x, Extent.y, "Ruin shot");
                // Straight-alpha RGBA8 cannot keep additive RGB brighter than alpha. Compare on opaque
                // black, composed before both renderers draw, so the reference retains all emitted light.
                const float Black[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
                BeginPass(CL, Compare.Texture.Texture, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
                RHI::CmdEndRenderPass(CL);
                RHI::Barriers::RasterToRaster(CL);
                Ruin.Draw(CL, Core, Doc, Compare.Texture.Texture, EFormat::RGBA8_UNORM, Extent.x, Extent.y, true,
                           nullptr, nullptr);
                Compare.Copy(CL);
                CachedRoots = Ruin.RootStats();
                SelectorBytes = Ruin.SelectorBytes;

                // Change only host slot resolution while earlier draws are still
                // recording. An in-place rewrite would corrupt Compare's table.
                std::swap(Ruin.TextureSources[PreviewKey], Ruin.TextureSources[AlternateKey]);
                for (int Variant = 0; Variant < 2; ++Variant)
                {
                    auto& Readback = Variant ? ReboundReference : Rebound;
                    BeginPass(CL, Readback.Texture.Texture, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
                    RHI::CmdEndRenderPass(CL);
                    RHI::Barriers::RasterToRaster(CL);
                    const bool WasBatching = Ruin.BatchTextures;
                    if (Variant) Ruin.BatchTextures = false;
                    Ruin.Draw(CL, Core, Doc, Readback.Texture.Texture, EFormat::RGBA8_UNORM,
                               Extent.x, Extent.y, true, nullptr, nullptr);
                    if (!Variant && Ruin.BatchTextures) Check(Ruin.SelectorBytes > 0, "replace rebound selectors");
                    Ruin.BatchTextures = WasBatching;
                    Readback.Copy(CL);
                }
                std::swap(Ruin.TextureSources[PreviewKey], Ruin.TextureSources[AlternateKey]);

                // Same passes and draw order, but copy every root independently.
                // Read back both after submission: reusing a mutable root would corrupt
                // earlier draws, while a missing key field would select the wrong texture/pass.
                BeginPass(CL, Uncached.Texture.Texture, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
                RHI::CmdEndRenderPass(CL);
                RHI::Barriers::RasterToRaster(CL);
                Ruin.ReuseRoots = false;
                Ruin.ReuseSelectors = false;
                Ruin.Draw(CL, Core, Doc, Uncached.Texture.Texture, EFormat::RGBA8_UNORM, Extent.x, Extent.y, true,
                           nullptr, nullptr);
                Ruin.ReuseRoots = true;
                Ruin.ReuseSelectors = true;
                UncachedRoots = Ruin.RootStats();
                UncachedSelectorBytes = Ruin.SelectorBytes;
                Uncached.Copy(CL);

                BeginPass(CL, Unbatched.Texture.Texture, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
                RHI::CmdEndRenderPass(CL);
                RHI::Barriers::RasterToRaster(CL);
                const bool WasBatching = Ruin.BatchTextures;
                Ruin.BatchTextures = false;
                Ruin.Draw(CL, Core, Doc, Unbatched.Texture.Texture, EFormat::RGBA8_UNORM, Extent.x, Extent.y, true,
                           nullptr, nullptr);
                Ruin.BatchTextures = WasBatching;
                UnbatchedRoots = Ruin.RootStats();
                Unbatched.Copy(CL);
#if RUIN_DEVELOPMENT_INSPECTOR
                InspectorReadback.Free();
                InspectorReadback.Make(Extent.x, Extent.y, "Inspector parity");
                BeginPass(CL, InspectorReadback.Texture.Texture, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
                RHI::CmdEndRenderPass(CL);
                RHI::Barriers::RasterToRaster(CL);
                Inspector.Draw(CL, Doc, InspectorReadback.Texture.Texture, EFormat::RGBA8_UNORM, Extent.x, Extent.y);
                InspectorReadback.Copy(CL);
#endif

                BeginPass(CL, Shot.Texture.Texture, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
                const RHI::FRect Whole { 0, (int)Extent.x, 0, (int)Extent.y };
                Scene.Draw(CL, EFormat::RGBA8_UNORM, Host.Time, Whole, Whole, true);
                RHI::CmdEndRenderPass(CL);
                RHI::Barriers::RasterToRaster(CL);
                Ruin.Draw(CL, Core, Doc, Shot.Texture.Texture, EFormat::RGBA8_UNORM, Extent.x, Extent.y, true,
                           DrawCanvas, &Host);
                RepeatedSelectorBytes = Ruin.SelectorBytes;
                Shot.Copy(CL);

                // Both hard rasterization and two AA widths, independent of Ruin's clipping and paint math.
                const bool SavedAA = Scene.Antialias;
                const float SavedWidth = Scene.AAWidth;
                const float Widths[3] = { 0.0f, 0.5f, 2.0f };
                for (int i = 0; i < 3; ++i)
                {
                    Triangles[i].Free();
                    Triangles[i].Make(96, 80, "Triangle AA check");
                    BeginPass(CL, Triangles[i].Texture.Texture, 96, 80, RHI::ELoadOp::Clear, Black);
                    Scene.Antialias = Widths[i] > 0;
                    Scene.AAWidth = Widths[i];
                    const RHI::FRect Small { 0, 96, 0, 80 };
                    Scene.Draw(CL, EFormat::RGBA8_UNORM, 0.83f, Small, Small, true);
                    RHI::CmdEndRenderPass(CL);
                    Triangles[i].Copy(CL);
                }
                Scene.Antialias = SavedAA;
                Scene.AAWidth = SavedWidth;
            }

            // The engine's frame, then the page over it.
            Target.BarrierToRender(CL);
            const EFormat Format = Target.GetFormat();
            const float Black[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
            BeginPass(CL, SwapImage, Extent.x, Extent.y, RHI::ELoadOp::Clear, Black);
            const RHI::FRect Whole { 0, (int)Extent.x, 0, (int)Extent.y };
            Scene.Draw(CL, Format, Host.Time, Whole, Whole, true);
            RHI::CmdEndRenderPass(CL);
            RHI::Barriers::RasterToRaster(CL);
            Ruin.Draw(CL, Core, Doc, SwapImage, Format, Extent.x, Extent.y, true, DrawCanvas, &Host);

#if RUIN_DEVELOPMENT_INSPECTOR
            Inspector.Draw(CL, Doc, SwapImage, Format, Extent.x, Extent.y);
#endif
            Target.Present(CL);

            if (bTestFrame)
            {
                RHI::WaitDeviceIdle();
                const uint8* Gpu = reinterpret_cast<const uint8*>(Compare.Memory.Cpu);
                WritePpm("ruin-gpu.ppm", Gpu, Compare.Width, Compare.Height);
                WritePpm("ruin-shot.ppm", reinterpret_cast<const uint8*>(Shot.Memory.Cpu), Shot.Width, Shot.Height);
                std::printf("Self-test at %.2f seconds\n", Time);
                if (!CompareWithCpu(Doc, Gpu, Compare.Width, Compare.Height)) Result = 1;
                const bool SameRoots = std::memcmp(Gpu, Uncached.Memory.Cpu, size_t(Compare.Width) * Compare.Height * 4) == 0;
                std::printf("Draw roots: %llu requests, %llu copies, %llu reuses, %llu payload bytes (%llu uncached), %llu table growths; identical: %s\n",
                    (unsigned long long)CachedRoots.Requests, (unsigned long long)CachedRoots.Copies,
                    (unsigned long long)CachedRoots.Reuses, (unsigned long long)CachedRoots.PayloadBytes,
                    (unsigned long long)UncachedRoots.PayloadBytes, (unsigned long long)CachedRoots.TableGrowths, SameRoots ? "yes" : "no");
                if (!SameRoots || CachedRoots.Failures || UncachedRoots.Failures || !CachedRoots.Reuses ||
                    CachedRoots.Requests != UncachedRoots.Requests || UncachedRoots.Copies != UncachedRoots.Requests ||
                    CachedRoots.PayloadBytes >= UncachedRoots.PayloadBytes || CachedRoots.TableGrowths) Result = 1;
                const bool SameImages = std::memcmp(Gpu, Unbatched.Memory.Cpu, size_t(Compare.Width) * Compare.Height * 4) == 0;
                std::printf("Texture batching: %s, %llu vs %llu draws, %llu selector bytes; identical: %s\n",
                    Ruin.BatchTextures ? "enabled" : "unsupported", (unsigned long long)CachedRoots.Requests,
                    (unsigned long long)UnbatchedRoots.Requests, (unsigned long long)SelectorBytes, SameImages ? "yes" : "no");
                if (!SameImages || (Ruin.BatchTextures && CachedRoots.Requests >= UnbatchedRoots.Requests)) Result = 1;
                std::printf("Selector uploads: %llu initial, %llu forced, %llu repeated bytes\n",
                    (unsigned long long)SelectorBytes, (unsigned long long)UncachedSelectorBytes,
                    (unsigned long long)RepeatedSelectorBytes);
                if (RepeatedSelectorBytes || (Ruin.BatchTextures && !UncachedSelectorBytes)) Result = 1;
                const size_t ImageBytes = size_t(Compare.Width) * Compare.Height * 4;
                const bool SameRebound = std::memcmp(Rebound.Memory.Cpu, ReboundReference.Memory.Cpu, ImageBytes) == 0;
                const bool ChangedRebound = std::memcmp(Gpu, Rebound.Memory.Cpu, ImageBytes) != 0;
                std::printf("In-flight selector replacement: reference %s, changed pixels %s\n",
                    SameRebound ? "matches" : "differs", ChangedRebound ? "yes" : "no");
                if (!SameRebound || !ChangedRebound) Result = 1;
                const float Widths[3] = { 0.0f, 0.5f, 2.0f };
                for (int i = 0; i < 3; ++i)
                {
                    const auto* Pixels = reinterpret_cast<const uint8*>(Triangles[i].Memory.Cpu);
                    if (!SceneReference::Check(Pixels, 96, 80, 0.83f, Widths[i])) Result = 1;
                    const char* Names[3] = { "triangle-hard.ppm", "triangle-aa-half.ppm", "triangle-aa-wide.ppm" };
                    WritePpm(Names[i], Pixels, 96, 80);
                }
                std::printf("Effect draws: %u root, %u layered\n", Ruin.RootEffects, Ruin.LayerEffects);
                if (!Ruin.RootEffects || !Ruin.LayerEffects) Result = 1;
                std::printf("Engine image instances: %u\n", Ruin.TextureDraws);
                if (!Ruin.TextureDraws) Result = 1;
#if RUIN_DEVELOPMENT_INSPECTOR
                RuinDocument* Overlay = ruin_document_inspector(Doc);
                Check(Overlay != nullptr, "inspector reopened for parity");
                std::printf("Inspector overlay: ");
                const auto* InspectorPixels = reinterpret_cast<const uint8*>(InspectorReadback.Memory.Cpu);
                if (!CompareWithCpu(Overlay, InspectorPixels, Extent.x, Extent.y, "inspector-cpu.ppm")) Result = 1;
                WritePpm("inspector-gpu.ppm", InspectorPixels, Extent.x, Extent.y);
#endif
                bDone = Frame == 4;
            }
            if (bAutoClose && Seconds > 6.0)
            {
                bDone = true;
            }
        }

        RHI::WaitDeviceIdle();
#if RUIN_DEVELOPMENT_INSPECTOR
        Inspector.Close();
        InspectorReadback.Free();
#endif
        Compare.Free();
        Uncached.Free();
        Unbatched.Free();
        Rebound.Free();
        ReboundReference.Free();
        Shot.Free();
        for (auto& Triangle : Triangles) Triangle.Free();
        FreeTexture(Preview);
        FreeTexture(Alternate);
        Ruin.Shutdown();
        Scene.Pipelines.Shutdown();
        ruin_core_free(Core);
        ruin_im_free(Immediate);
        ruin_document_free(Doc);
        return Result;
    }
}

int main(int ArgC, char** ArgV)
{
    Memory::Initialize();

    FApplicationGlobalState GlobalState("RuinDemo Main");
    Jobs::Initialize();

    FCommandLine ParsedCommandLine { ArgC, ArgV };
    Global::GCommandLine = &ParsedCommandLine;

    FWindow Window(FWindowSpecs{ .Title = "Ruin in Lumina", .Extent = { 1400, 960 } });

    RHI::CreateDevice(RHI::FDeviceDesc{ .bValidation = !ParsedCommandLine.Has("novalidation") });

    FSpirVShaderCompiler ShaderCompiler;
    Global::GShaderCompiler = &ShaderCompiler;

    RHI::FSwapchainTarget Target;
    Target.Initialize(RHI::CreateSurface(Window.GetWindow()), Window.GetExtent());

    const int Result = Run(Window, Target, ParsedCommandLine.Has("selftest"), ParsedCommandLine.Has("autoclose"), ParsedCommandLine.Has("uniform-images"));

    RHI::WaitDeviceIdle();
    Target.Shutdown();

    Global::GShaderCompiler = nullptr;
    RHI::FreeDevice();

    Jobs::Shutdown();
    Global::GCommandLine = nullptr;

    return Result;
}
