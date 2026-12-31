#pragma once

// A page as a panel in a Lumina world, drawn straight into the frame with no texture of it between: sharp at any distance,
// what its translateZ lifts standing off it, and hidden by what's in front. Lumina calls it back once the scene is lit and
// before bloom, exposure and the tone mapper (ERenderStage::AfterTranslucency), with the frame, its depth and the camera.
//
// The page's other passes (blurs, masks, faded groups) are drawn into textures by FRuinBackend, as any page's are. Moving
// the camera or the panel changes 224 bytes and uploads nothing of the page. docs/world.md has the contract.

#include "RuinBackend.h"
#include "World/Scene/RenderScene/RenderCallbacks.h"
#include "World/Subsystems/CameraSubsystem.h"

#include <array>

namespace RuinLumina
{
    // Mirrors FRuinWorldArgs in RuinWorld.slang.
    struct FRuinWorldArgs
    {
        FRuinArgs Paint;
        GPUPtr    World   = 0;
        uint32    Depth   = 0;
        uint32    Through = 0;
    };
    static_assert(sizeof(FRuinWorldArgs) == 104, "FRuinWorldArgs matches RuinWorld.slang");

    // The view that a frame's camera has of a panel: `Place` puts it in the world, its middle at the origin, y up and
    // forward, +z, toward its reader. `Width` is how wide it is there, in Lumina's meters.
    inline RuinWorldView PanelView(const FRenderContext& Context, const FMatrix4& Place, float Width, float PageWidth,
                                   float PageHeight)
    {
        RuinWorldView View = ruin_world_view(PageWidth, PageHeight);

        // From the page's pixels to meters around the camera. Their y goes down, and Lumina's world is left-handed: the right
        // of who faces the panel is its -x. The camera's place is taken off both sides, so that text keeps still far from
        // the world's origin.
        const float Meters = Width / PageWidth;
        FMatrix4 Local = Place;
        Local[0] = Local[0] * -Meters;
        Local[1] = Local[1] * -Meters;
        Local[2] = Local[2] * Meters;
        Local[3] = Local[3] - FVector4(Context.Camera.Location, 0.0f);
        FMatrix4 Look = Context.Camera.View;
        Look[3] = FVector4(0.0f, 0.0f, 0.0f, 1.0f);
        const FMatrix4& Projection = Context.Camera.Projection;
        const FMatrix4 ToClip = Projection * Look * Local;
        for (int Column = 0; Column < 4; ++Column)
        {
            for (int Row = 0; Row < 4; ++Row)
            {
                // Lumina's projection has Vulkan's y in it, which goes down.
                View.panel_to_clip[Column * 4 + Row] = Row == 1 ? -ToClip[Column][Row] : ToClip[Column][Row];
            }
        }

        const float FrameWidth = float(Context.SceneColor.Extent.x);
        const float FrameHeight = float(Context.SceneColor.Extent.y);
        const float Frame[4] = { 0.0f, 0.0f, FrameWidth, FrameHeight };
        std::memcpy(View.view, Frame, sizeof(Frame));
        std::memcpy(View.depth_view, Frame, sizeof(Frame));

        // A depth is A + B / distance, whichever way around the camera has near and far.
        const float A = Projection[2][2] * Projection[2][3];
        const float B = Projection[3][2];
        View.depth_decode[0] = 1.0f / B;
        View.depth_decode[1] = -A / B;
        View.near_plane = Context.Camera.NearPlane;
        return View;
    }

    // The point of the page, in its CSS pixels, that a ray in the world meets, on a panel in the same `Place`, or false.
    inline bool PanelPoint(const FMatrix4& Place, const RuinWorldPanel& Panel, const SWorldRay& Ray, float Point[2])
    {
        const FMatrix4 ToPanel = Math::Inverse(Place);
        const FVector4 Origin = ToPanel * FVector4(Ray.Origin, 1.0f);
        const FVector4 Direction = ToPanel * FVector4(Ray.Direction, 0.0f);
        const float From[3] = { -Origin.x, Origin.y, Origin.z };
        const float Along[3] = { -Direction.x, Direction.y, Direction.z };
        return Ray.bValid && ruin_world_trace(&Panel, From, Along, Point, nullptr);
    }

    class FRuinWorldPanel : public FRuinBackend
    {
    public:
        // The shaders, from the text of RuinPaint.slang and RuinWorld.slang. The one that draws anything waits until a page
        // needs it.
        bool Compile(const std::string& PaintBindings, const std::string& WorldBindings)
        {
            const RuinStr Math = ruin_shader_hlsl();
            const RuinStr WorldMath = ruin_world_shader_hlsl();
            const std::string Page = std::string(Math.ptr, Math.len) + "\n" + PaintBindings;
            Source = "#define RUIN_WORLD 1\n#define RUIN_LINEAR_BLEND 1\n" + std::string(Math.ptr, Math.len) + "\n" +
                     std::string(WorldMath.ptr, WorldMath.len) + "\n" + PaintBindings + "\n" + WorldBindings;
            // The page's own layers hold sRGB colors, as on any screen: the world's shaders make them light.
            Paint.Queue(Page, "vs", "fs", "RuinPaint", true);
            Mark.Queue(Source, "mark_vs", "mark_fs", "RuinWorldMark", true);
            Backdrop.Queue(Source, "backdrop_vs", "backdrop_fs", "RuinWorldBackdrop", false, RHI::ETopology::TriangleList);
            for (size_t Kind = 0; Kind < Whole; ++Kind)
            {
                QueueKind(Kind);
            }
            Global::GShaderCompiler->Flush();
            bool bOk = Paint.Compiled() && Mark.Compiled() && Backdrop.Compiled();
            for (size_t Kind = 0; Kind < Whole; ++Kind)
            {
                bOk = Kinds[Kind].Compiled() && bOk;
            }
            return bOk;
        }

        void Shutdown()
        {
            for (FPipelineSet& Kind : Kinds)
            {
                Kind.Shutdown();
            }
            Mark.Shutdown();
            Backdrop.Shutdown();
            FRuinBackend::Shutdown();
        }

        // Draws the page, once ruin_core_update has read its document, into the frame of a callback after the scene's
        // translucency. A page that several worlds or views show is uploaded with `bUpload` for the first of a frame alone.
        void DrawInWorld(FRenderContext& Context, RuinCore* Core, RuinDocument* Doc, const RuinWorldView& View,
                         bool bUpload = true)
        {
            RHI::FCmdListH CL = Context.CmdList;
            if (bUpload)
            {
                Upload(CL, Core);
                // Its layers, and no root.
                Draw(CL, Core, Doc, RHI::FTextureH{}, EFormat::UNKNOWN, 0, 0, true, nullptr, nullptr);
            }
            float Record[RUIN_WORLD_FLOATS];
            if (!Context.SceneDepth.IsValid() || !ruin_core_is_prepared(Core) || ruin_core_pass_count(Core) == 0 ||
                !ruin_world_record(&View, Record))
            {
                return;
            }
            std::array<float, RUIN_WORLD_FLOATS> Rows;
            std::memcpy(Rows.data(), Record, sizeof(Record));
            World = RHI::CopyTransient(Rows);
            Depth = Context.SceneDepth.Index;

            RuinPass Root;
            CheckStatus(ruin_core_pass(Core, 0, &Root), "read the root pass");
            const GPUPtr Globals = GlobalsOf(Root);
            const FRenderTexture& Scene = Context.SceneColor;

            bool bOpen = false;
            auto Open = [&]
            {
                if (!bOpen)
                {
                    BeginPass(CL, Scene.Texture, Scene.Extent.x, Scene.Extent.y, RHI::ELoadOp::Load, nullptr);
                    bOpen = true;
                }
            };
            auto Close = [&]
            {
                if (bOpen)
                {
                    RHI::CmdEndRenderPass(CL);
                    RHI::Barriers::RasterToRead(CL);
                    bOpen = false;
                }
            };
            auto DrawKind = [&](size_t Kind, uint32 First, uint32 End, const FRuinArgs& Paint)
            {
                if (Kind == Whole && !bAskedWhole)
                {
                    bAskedWhole = true;
                    QueueKind(Whole);
                    Global::GShaderCompiler->Flush();
                    bWhole = Kinds[Whole].Compiled();
                }
                if (End > First && (Kind != Whole || bWhole))
                {
                    Open();
                    RHI::CmdSetPipeline(CL, Kinds[Kind].For(Scene.Format));
                    RHI::CmdDraw(CL, WorldRoot(Paint), RUIN_WORLD_VERTICES, End - First, 0, First);
                }
            };
            auto DrawRuns = [&](uint32 First, uint32 End, const FRuinArgs& Paint)
            {
                size_t Count = 0;
                const RuinRun* Runs = ruin_core_world_runs(Core, First, End, &Count);
                for (size_t I = 0; I < Count; ++I)
                {
                    DrawKind(KindOf(Runs[I]), Runs[I].first, Runs[I].end, Paint);
                }
            };

            size_t ItemCount = 0;
            const RuinPassItem* Items = ruin_core_pass_items(Core, 0, &ItemCount);
            // The core's list is one scratch array: a backdrop's own passes are read into it.
            const std::vector<RuinPassItem> Own(Items, Items + ItemCount);
            for (const RuinPassItem& Item : Own)
            {
                switch (Item.kind)
                {
                case RUIN_ITEM_INSTANCES:
                    DrawRuns(Item.first, Item.end, MakeArgs(Globals, Empty.Slot, Empty.Slot));
                    break;
                case RUIN_ITEM_IMAGE:
                    DrawRuns(Item.first, Item.end, MakeArgs(Globals, Empty.Slot, Empty.Slot, PictureSlot(Item.texture)));
                    break;
                case RUIN_ITEM_LAYER:
                case RUIN_ITEM_MASKED:
                {
                    uint32 Layer = 0;
                    if (PassTexture(Core, Item.pass, Layer))
                    {
                        uint32 Mask = Empty.Slot;
                        if (Item.kind == RUIN_ITEM_MASKED)
                        {
                            PassTexture(Core, Item.mask_pass, Mask);
                        }
                        DrawKind(Pictures, Item.first, Item.end, MakeArgs(Globals, Layer, Mask));
                    }
                    break;
                }
                case RUIN_ITEM_BACKDROP:
                    Close();
                    DrawBackdrop(CL, Core, Item.index, Scene);
                    break;
                default:
                    // Its canvases and effects have passes of their own.
                    break;
                }
            }
            if (View.pointer_color[3] > 0.0f)
            {
                Open();
                RHI::CmdSetPipeline(CL, Mark.For(Scene.Format));
                RHI::CmdDraw(CL, WorldRoot(MakeArgs(Globals, Empty.Slot, Empty.Slot)), 4, 1, 0, 0);
            }
            Close();
        }

    private:
        // The kinds of run, each with the smallest shader that draws it.
        enum EKind : size_t { Plain, PlainGradients, Boxes, Gradients, Pictures, Path, Whole, KindCount };

        static size_t KindOf(const RuinRun& Run)
        {
            switch (Run.shading)
            {
            case RUIN_SHADING_PLAIN:     return Plain;
            case RUIN_SHADING_PLAIN_GRADIENTS: return PlainGradients;
            case RUIN_SHADING_BOXES:     return Boxes;
            case RUIN_SHADING_GRADIENTS: return Gradients;
            case RUIN_SHADING_PICTURES:  return Pictures;
            case RUIN_SHADING_PATH:      return Path;
            default:                     return Whole;
            }
        }

        void QueueKind(size_t Kind)
        {
            static constexpr const char* Fragments[KindCount] = { "world_plain", "world_plain_gradients", "world_boxes",
                                                                  "world_gradients", "world_pictures", "world_path",
                                                                  "world_whole" };
            Kinds[Kind].Queue(Source, "world_vs", Fragments[Kind], Fragments[Kind], true);
        }

        GPUPtr WorldRoot(const FRuinArgs& Paint, uint32 Through = 0) const
        {
            return RHI::CopyTransient(FRuinWorldArgs{ Paint, World, Depth, Through });
        }

        // A backdrop filter over the scene: what the scene has under each of its texels goes into its layer, then the
        // filter's passes are drawn over that.
        void DrawBackdrop(RHI::FCmdListH CL, RuinCore* Core, uint32 Index, const FRenderTexture& Scene)
        {
            RuinBackdropCopy Copy;
            CheckStatus(ruin_core_backdrop_copy(Core, 0, Index, &Copy), "read a backdrop's copy");
            uint32 Pass = 0;
            uint32 Through = 0;
            const bool bSees = ruin_core_backdrop_in_world(Core, Index, &Pass, &Through);
            RuinPass Into;
            CheckStatus(ruin_core_pass(Core, bSees ? Pass : Copy.pass, &Into), "read a backdrop's pass");
            if (Into.target == 0 || Into.target > Targets.size())
            {
                return;
            }
            const FTexture& Dest = Targets[Into.target - 1];
            BeginPass(CL, Dest.Texture, Dest.Width, Dest.Height, RHI::ELoadOp::Clear, nullptr);
            if (bSees)
            {
                RHI::CmdSetScissor(CL, ScissorOf(Into));
                RHI::CmdSetPipeline(CL, Backdrop.For(EFormat::RGBA8_UNORM));
                RHI::CmdDraw(CL, WorldRoot(MakeArgs(GlobalsOf(Into), Scene.Index, Empty.Slot), Through), 3, 1, 0, 0);
            }
            RHI::CmdEndRenderPass(CL);
            RHI::Barriers::RasterToRead(CL);
            for (uint32 Q = Copy.first_pass; Q < Copy.end_pass; ++Q)
            {
                DrawLate(CL, Core, Q);
            }
        }

        std::string  Source;
        FPipelineSet Kinds[KindCount];
        FPipelineSet Mark;
        FPipelineSet Backdrop;
        bool         bAskedWhole = false;
        bool         bWhole = false;
        GPUPtr       World = 0;
        uint32       Depth = 0;
    };
}
