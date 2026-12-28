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
#include "RuinBackend.h"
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
using namespace RuinLumina;

namespace
{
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

    std::string ExeDirectory()
    {
        char Path[MAX_PATH] = {};
        const DWORD Length = GetModuleFileNameA(nullptr, Path, MAX_PATH);
        std::string Dir(Path, Length);
        const size_t Slash = Dir.find_last_of("\\/");
        return Slash == std::string::npos ? std::string(".") : Dir.substr(0, Slash);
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
