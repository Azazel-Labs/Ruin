#include "RuinWorldDraw.h"

#include "Engine/World.h"
#include "FXRenderingUtils.h"
#include "PostProcess/PostProcessMaterialInputs.h"
#include "ProfilingDebugging/RealtimeGPUProfiler.h"
#include "RenderGraphBuilder.h"
#include "SceneInterface.h"
#include "SceneManagement.h"
#include "SceneView.h"
#include "SceneViewExtension.h"
#include "ScreenPass.h"
#include "UObject/UObjectIterator.h"

#include "Ferreal/RuinView.h"
#include "RuinPanelComponent.h"
#include "RuinPanelSeen.h"
#include "RuinPanelShape.h"
#include "RuinRenderer.h"

DECLARE_GPU_STAT(RuinWorld);
DECLARE_GPU_STAT(RuinWorldCopy);

/** A panel as the render thread has it for a frame. */
struct FRuinWorldPanel
{
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> Renderer;
	TSharedPtr<FRuinPanelSeen, ESPMode::ThreadSafe> Seen;
	/** From panel space (the page's pixels from its middle: x right, y down, z to the reader) to the world. */
	FMatrix ToWorld;
	FBoxSphereBounds Bounds;
	float Radius;
	/** CSS pixels to a pixel of the page. */
	float Css;
	FVector4f Glow;
	FVector4f Wear;
	FVector4f Mark;
	FVector4f MarkColor;
	/** Its page, for profilers. */
	FString Name;
};

class FRuinWorldExtension final : public FSceneViewExtensionBase
{
public:
	FRuinWorldExtension(const FAutoRegister& Register) : FSceneViewExtensionBase(Register) {}

	// After everything has ticked, so a panel is where this frame has it.
	virtual void BeginRenderViewFamily(FSceneViewFamily& Family) override
	{
		TArray<FRuinWorldPanel> Now;
		for (TObjectIterator<URuinPanelComponent> It; It; ++It)
		{
			if (!It->IsRegistered() || !It->IsVisible() || !It->GetWorld() || It->GetWorld()->Scene != Family.Scene) { continue; }
			URuinView* View = It->View;
			if (!View || !View->InWorld()) { continue; }
			const FIntPoint Size = View->GetFrameSize(0);
			const TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> Renderer = View->GetRenderer(0);
			if (!Renderer || Size.X <= 0) { continue; }
			const double Cm = It->Width / Size.X;
			const FMatrix ToLocal(FPlane(0, -Cm, 0, 0), FPlane(0, 0, -Cm, 0), FPlane(Cm, 0, 0, 0), FPlane(0, 0, 0, 1));
			const float Css = (float)It->PageSize.X / Size.X;
			const FRuinPanelShape Bent = It->Shape();
			const double Time = It->GetWorld()->GetTimeSeconds();
			// As the hologram material has it.
			const double Jump = FMath::Frac(FMath::Sin(FMath::Frac(FMath::Floor(Time * 30) * 12.9898 / UE_TWO_PI) * UE_TWO_PI) * 43758.5453);
			const double Sway = 0.5 + 0.5 * FMath::Sin(Time * 7.3) * FMath::Sin(Time * 3.1);
			const double Flicker = 1 - It->Flicker * (0.65 * Jump * Jump + 0.35 * Sway);
			// The ring closes on the dot as it presses.
			const float Ring = It->bPointer && It->bShowPointer ? (It->bPressed ? 7 : 11) / Css : 0;
			const FLinearColor Color = It->PointerColor;
			Now.Add({ Renderer, It->Seen, ToLocal * It->GetComponentTransform().ToMatrixWithScale(), It->Bounds,
				(float)(Bent.Radius / Cm), Css,
				// Over so little that a page can lie on a surface: each thing on it fades by itself, so bright shows through dark.
				FVector4f(It->Brightness, It->Opacity, It->Ghost, 0.2f),
				FVector4f(It->ScanLines, (float)Flicker, (float)FMath::Fmod(Time, 1000.0 / 0.11), It->Behind),
				FVector4f(It->PointerAt.X / Css, It->PointerAt.Y / Css, Ring, Bent.Radius == 0 ? 0 : (float)Bent.Bend),
				FVector4f(Color.R * Color.A, Color.G * Color.A, Color.B * Color.A, Color.A), It->Page });
		}
		ENQUEUE_RENDER_COMMAND(RuinWorldPanels)([Self = StaticCastSharedRef<FRuinWorldExtension>(AsShared()), Now = MoveTemp(Now)](FRHICommandListImmediate&) mutable
		{
			Self->Panels = MoveTemp(Now);
		});
	}

	// After the frame is put together from earlier ones, before bloom and the tonemapper: where the hologram material draws.
	virtual void SubscribeToPostProcessingPass(EPostProcessingPass Pass, const FSceneView& View, FPostProcessingPassDelegateArray& Callbacks, bool) override
	{
		if (Pass == EPostProcessingPass::MotionBlur && Panels.Num() > 0 && View.IsPerspectiveProjection())
		{
			Callbacks.Add(FPostProcessingPassDelegate::CreateSP(this, &FRuinWorldExtension::Draw));
		}
	}

private:
	FScreenPassTexture Draw(FRDGBuilder& GraphBuilder, const FSceneView& View, const FPostProcessMaterialInputs& Inputs)
	{
		FScreenPassRenderTarget Output = Inputs.OverrideOutput;
		const FScreenPassTexture Color = FScreenPassTexture::CopyFromSlice(GraphBuilder, Inputs.GetInput(EPostProcessMaterialInput::SceneColor));
		const auto& Textures = Inputs.SceneTextures.SceneTextures;
		FRDGTextureRef Depth = Textures ? Textures->GetContents()->SceneDepthTexture : nullptr;
		// The farthest first: each is drawn over those behind it.
		TArray<const FRuinWorldPanel*> Shown;
		for (const FRuinWorldPanel& Panel : Panels)
		{
			if (Panel.Seen->IsIn(View)) { Shown.Add(&Panel); }
		}
		const FVector From = View.ViewMatrices.GetViewOrigin();
		Shown.StableSort([&From](const FRuinWorldPanel& A, const FRuinWorldPanel& B) { return FVector::DistSquared(From, A.Bounds.Origin) > FVector::DistSquared(From, B.Bounds.Origin); });
		if (!Depth || Shown.IsEmpty()) { return Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder); }
		if (!Output.IsValid() && !Color.Texture->IsExternal() && !Color.Texture->IsExtracted()
			&& EnumHasAllFlags(Color.Texture->Desc.Flags, TexCreate_RenderTargetable | TexCreate_ShaderResource))
		{
			Output = FScreenPassRenderTarget(Color, ERenderTargetLoadAction::ELoad);
		}
		else
		{
			// The pass that gave this texture keeps it, for the next frame.
			RDG_EVENT_SCOPE_STAT(GraphBuilder, RuinWorldCopy, "RuinWorldCopy");
			if (!Output.IsValid())
			{
				Output = FScreenPassRenderTarget::CreateFromInput(GraphBuilder, Color, ERenderTargetLoadAction::ENoAction, TEXT("Ruin.World"));
			}
			AddDrawTexturePass(GraphBuilder, View, Color, Output);
		}
		RDG_EVENT_SCOPE_STAT(GraphBuilder, RuinWorld, "RuinWorld");

		const FIntRect Port = Output.ViewRect;
		const FVector2D Size(Port.Size());
		const FViewMatrices& Matrices = View.ViewMatrices;
		// The frame has no jitter by now, but the depth has this frame's.
		const FMatrix Projection = Matrices.GetViewToClipNoAA();
		const FMatrix ToClip = Matrices.GetWorldToView() * Projection;
		const FMatrix FromView = Matrices.GetViewToWorld();
		const FIntRect DepthPort = UE::FXRenderingUtils::GetRawViewRectUnsafe(View);
		const FVector2D DepthSize(DepthPort.Size());
		const FVector2D Jitter = Matrices.GetTemporalAAJitter() * FVector2D(0.5, -0.5) * DepthSize;
		const float Exposure = View.State ? View.State->GetPreExposure() : 1;
		// What pixel (X, Y) of the view looks along, for one cm of view depth.
		const auto Ray = [&](double X, double Y)
		{
			const FVector2D Ndc(2 * X / Size.X - 1, 1 - 2 * Y / Size.Y);
			return FVector(FromView.TransformVector(FVector((Ndc.X - Projection.M[2][0]) / Projection.M[0][0], (Ndc.Y - Projection.M[2][1]) / Projection.M[1][1], 1)));
		};
		for (const FRuinWorldPanel* Each : Shown)
		{
			const FRuinWorldPanel& Panel = *Each;
			const FMatrix FromWorld = Panel.ToWorld.Inverse();
			const FVector4 Corner = FromWorld.TransformVector(Ray(0, 0));
			FRuinWorldView World;
			World.View = Port;
			World.PanelToClip = FMatrix44f(Panel.ToWorld * ToClip);
			World.Eye = FVector3f(FVector(FromWorld.TransformPosition(Matrices.GetViewOrigin())));
			World.Ray = FVector3f(FVector(Corner));
			World.RayX = FVector3f(FVector(FromWorld.TransformVector(Ray(1, 0)) - Corner));
			World.RayY = FVector3f(FVector(FromWorld.TransformVector(Ray(0, 1)) - Corner));
			World.Radius = Panel.Radius;
			World.Depth = Depth;
			World.DepthMap = FVector4f(DepthSize.X / Size.X, DepthSize.Y / Size.Y, DepthPort.Min.X + Jitter.X, DepthPort.Min.Y + Jitter.Y);
			World.DepthDecode = View.InvDeviceZToWorldZTransform;
			World.Glow = Panel.Glow;
			World.Glow.X *= Exposure;
			World.Wear = Panel.Wear;
			World.Css = Panel.Css;
			World.Mark = Panel.Mark;
			World.MarkColor = Panel.MarkColor;
			if (World.Mark.W == (float)ERuinBend::TopToBottom)
			{
				// The shader bends about y alone: the space it bends this one in has x and y in each other's places.
				for (FVector3f* Way : { &World.Eye, &World.Ray, &World.RayX, &World.RayY }) { Swap(Way->X, Way->Y); }
				for (int32 C = 0; C < 4; ++C) { Swap(World.PanelToClip.M[0][C], World.PanelToClip.M[1][C]); }
			}
			// From behind a flat one there's nothing to draw when it doesn't show there.
			if (World.Radius == 0 && World.Eye.Z <= 0 && Panel.Wear.W <= 0) { continue; }
			FRuinSurface Surface;
			Surface.bClear = false;
			Surface.World = &World;
			RDG_EVENT_SCOPE(GraphBuilder, "%s", *Panel.Name);
			Panel.Renderer->Draw(GraphBuilder, Output.Texture, Surface);
		}
		return MoveTemp(Output);
	}

	/** Render thread. */
	TArray<FRuinWorldPanel> Panels;
};

static TSharedPtr<FRuinWorldExtension, ESPMode::ThreadSafe> Extension;

void RuinWorldDraw::Start()
{
	if (!Extension) { Extension = FSceneViewExtensions::NewExtension<FRuinWorldExtension>(); }
}

void RuinWorldDraw::Stop()
{
	Extension.Reset();
}
