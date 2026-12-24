#include "RuinViewBase.h"

#include "Engine/GameViewportClient.h"
#include "Engine/TextureRenderTarget2D.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "RenderingThread.h"
#include "TextureResource.h"
#include "Widgets/SWeakWidget.h"

#include "RuinRenderer.h"
#include "SRuinView.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuin, Log, All);

URuinViewBase::URuinViewBase(const FObjectInitializer& ObjectInitializer)
	: Super(ObjectInitializer)
{
}

void URuinViewBase::BeginFrame(int32 Slot, int32 Width, int32 Height, TConstArrayView<uint32> Capacities, int32 AtlasSize,
	int32 AtlasLayers, int32 ImageAtlasSize, TConstArrayView<uint32> LayerTargets)
{
	Width = FMath::Max(Width, 1);
	Height = FMath::Max(Height, 1);
	FrameSizes.Add(Slot, FIntPoint(Width, Height));
	if (!bDirectSlate || Slot > 1) { PrepareTexture(Slot); }

	Pending = MakeShared<FRuinFrame>();
	PendingSlot = Slot;
	Pending->Size = FIntPoint(Width, Height);
	for (int32 B = 0; B < FMath::Min<int32>(Capacities.Num(), RuinBuffer::Count); ++B)
	{
		Pending->Capacities[B] = Capacities[B];
	}
	Pending->AtlasSize = (uint32)FMath::Max(AtlasSize, 1);
	Pending->AtlasLayers = (uint32)FMath::Max(AtlasLayers, 1);
	Pending->ImageAtlasSize = (uint32)FMath::Max(ImageAtlasSize, 1);
	for (int32 I = 0; I + 1 < LayerTargets.Num(); I += 2)
	{
		Pending->Targets.Add(FIntPoint((int32)LayerTargets[I], (int32)LayerTargets[I + 1]));
	}
}

void URuinViewBase::SetDirectSlate(bool bEnabled)
{
	check(IsInGameThread());
	if (!Renderers.IsEmpty())
	{
		UE_LOG(LogRuin, Warning, TEXT("Choose Ruin presentation before submitting frames"));
		return;
	}
	bDirectSlate = bEnabled;
	if (Widget) { Widget->ForceVolatile(bEnabled); }
}

UTextureRenderTarget2D* URuinViewBase::PrepareTexture(int32 Slot)
{
	check(IsInGameThread());
	const FIntPoint Size = FrameSizes.FindRef(Slot);
	if (Size.X <= 0 || Size.Y <= 0) { return nullptr; }
	const int32 Width = Size.X, Height = Size.Y;
	TObjectPtr<UTextureRenderTarget2D>& Target = RenderTargets.FindOrAdd(Slot);
	if (!Target)
	{
		Target = NewObject<UTextureRenderTarget2D>(this, NAME_None, RF_Transient);
		Target->ClearColor = FLinearColor::Transparent;
		Target->Filter = TF_Nearest;
		Target->AddressX = TA_Clamp;
		Target->AddressY = TA_Clamp;
		// Not sRGB: Ruin blends sRGB-encoded values, as browsers do, so the hardware mustn't convert.
		Target->InitCustomFormat(Width, Height, PF_R8G8B8A8, true);
	}
	else if (Target->SizeX != Width || Target->SizeY != Height)
	{
		Target->ResizeTarget(Width, Height);
	}

	return Target;
}

void URuinViewBase::WriteBuffer(int32 Buffer, uint32 Offset, TConstArrayView<uint8> Data)
{
	if (Pending && Buffer >= 0)
	{
		Pending->AddBufferWrite((uint32)Buffer, Offset, Data);
	}
}

void URuinViewBase::WriteTexels(bool bImage, int32 Layer, int32 X, int32 Y, int32 Width, int32 Height,
	TConstArrayView<uint8> Pixels)
{
	if (Pending && Layer >= 0 && X >= 0 && Y >= 0 && Width > 0 && Height > 0)
	{
		Pending->AddTexelWrite(bImage, (uint32)Layer, (uint32)X, (uint32)Y, (uint32)Width, (uint32)Height, Pixels);
	}
}

void URuinViewBase::SetPasses(TConstArrayView<uint32> Passes)
{
	if (Pending)
	{
		Pending->Passes = TArray<uint32>(Passes.GetData(), Passes.Num());
	}
}

void URuinViewBase::SetCanvasRenderer(int32 Slot, TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> Renderer)
{
	check(IsInGameThread());
	if (Renderer)
	{
		CanvasRenderers.Add(Slot, MoveTemp(Renderer));
	}
	else
	{
		CanvasRenderers.Remove(Slot);
	}
}

void URuinViewBase::SubmitFrame()
{
	if (!Pending)
	{
		return;
	}
	const bool bDirect = bDirectSlate && PendingSlot <= 1;
	UTextureRenderTarget2D* Target = bDirect ? nullptr : RenderTargets.FindRef(PendingSlot);
	FTextureRenderTargetResource* Resource = Target ? Target->GameThread_GetRenderTargetResource() : nullptr;
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe>& Renderer = Renderers.FindOrAdd(PendingSlot);
	if (!Renderer)
	{
		Renderer = MakeShared<FRuinRenderer, ESPMode::ThreadSafe>();
	}
	Pending->CanvasRenderer = CanvasRenderers.FindRef(PendingSlot);
	ENQUEUE_RENDER_COMMAND(RuinDraw)(
		[Renderer = Renderer, Resource, Frame = MoveTemp(*Pending)](FRHICommandListImmediate& RHICmdList) mutable
		{
			FRDGBuilder GraphBuilder(RHICmdList);
			const uint32 Before = Renderer->Unsupported();
			Renderer->Upload(GraphBuilder, MoveTemp(Frame));
			if (Resource)
			{
				FRDGTextureRef Into = RegisterExternalTexture(GraphBuilder, Resource->GetRenderTargetTexture(), TEXT("Ruin.Target"));
				Renderer->Draw(GraphBuilder, Into, {});
				GraphBuilder.SetTextureAccessFinal(Into, ERHIAccess::SRVMask);
			}
			GraphBuilder.Execute();
			if (Before == 0 && Renderer->Unsupported() > 0)
			{
				UE_LOG(LogRuin, Warning, TEXT("Ruin: a host canvas has no renderer, or its renderer declined the draw"));
			}
		});
	Pending.Reset();
}

TArray<uint8> URuinViewBase::ReadPixels(int32 Slot)
{
	TArray<uint8> Pixels;
	UTextureRenderTarget2D* Target = PrepareTexture(Slot);
	if (bDirectSlate && Slot <= 1 && Target)
	{
		const auto Renderer = Renderers.FindRef(Slot);
		auto* Capture = Target->GameThread_GetRenderTargetResource();
		if (Renderer)
		{
			ENQUEUE_RENDER_COMMAND(RuinCapture)([Renderer, Capture](FRHICommandListImmediate& Cmd)
			{
				FRDGBuilder Graph(Cmd);
				auto* Into = RegisterExternalTexture(Graph, Capture->GetRenderTargetTexture(), TEXT("Ruin.Capture"));
				Renderer->Draw(Graph, Into, {});
				Graph.SetTextureAccessFinal(Into, ERHIAccess::SRVMask);
				Graph.Execute();
			});
		}
	}
	FTextureRenderTargetResource* Resource = Target ? Target->GameThread_GetRenderTargetResource() : nullptr;
	if (!Resource)
	{
		return Pixels;
	}
	TArray<FColor> Colors;
	FReadSurfaceDataFlags Flags(RCM_UNorm, CubeFace_MAX);
	Flags.SetLinearToGamma(false);
	// Supply the requested size: the resource's size can still describe the previous texture until the
	// queued resize executes. ReadPixels drains that queue, but chooses its default rectangle beforehand.
	if (!Resource->ReadPixels(Colors, Flags, FIntRect(0, 0, Target->SizeX, Target->SizeY)))
	{
		return Pixels;
	}
	Pixels.SetNumUninitialized(Colors.Num() * 4);
	for (int32 I = 0; I < Colors.Num(); ++I)
	{
		Pixels[I * 4 + 0] = Colors[I].R;
		Pixels[I * 4 + 1] = Colors[I].G;
		Pixels[I * 4 + 2] = Colors[I].B;
		Pixels[I * 4 + 3] = Colors[I].A;
	}
	return Pixels;
}

void URuinViewBase::ReleaseSlot(int32 Slot)
{
	CanvasRenderers.Remove(Slot);
	FrameSizes.Remove(Slot);
	RenderTargets.Remove(Slot);
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> Renderer;
	if (Renderers.RemoveAndCopyValue(Slot, Renderer) && Renderer)
	{
		// Its GPU buffers go on the render thread, after the frames that use them.
		ENQUEUE_RENDER_COMMAND(RuinRelease)([Renderer = MoveTemp(Renderer)](FRHICommandListImmediate&) mutable { Renderer.Reset(); });
	}
}

void URuinViewBase::SetCursor(int32 Shape)
{
	static const EMouseCursor::Type Shapes[] = {
		EMouseCursor::Default,
		EMouseCursor::Hand,
		EMouseCursor::TextEditBeam,
		EMouseCursor::Crosshairs,
		EMouseCursor::CardinalCross,
		EMouseCursor::SlashedCircle,
		EMouseCursor::ResizeLeftRight,
		EMouseCursor::ResizeUpDown,
		EMouseCursor::GrabHandClosed,
		EMouseCursor::None,
	};
	Cursor = Shape >= 0 && Shape < UE_ARRAY_COUNT(Shapes) ? Shapes[Shape] : EMouseCursor::Default;
}

TSharedRef<SWidget> URuinViewBase::TakeWidget()
{
	if (!Widget.IsValid())
	{
		Widget = SNew(SRuinView, this);
	}
	return Widget.ToSharedRef();
}

void URuinViewBase::AddToViewport(UGameViewportClient* Viewport, int32 ZOrder)
{
	if (!Viewport)
	{
		return;
	}
	RemoveFromViewport();
	Viewport->AddViewportWidgetContent(TakeWidget(), ZOrder);
	ShownIn = Viewport;
}

void URuinViewBase::RemoveFromViewport()
{
	if (UGameViewportClient* Viewport = ShownIn.Get(); Viewport && Widget.IsValid())
	{
		Viewport->RemoveViewportWidgetContent(Widget.ToSharedRef());
	}
	ShownIn.Reset();
}

UTextureRenderTarget2D* URuinViewBase::GetTarget(int32 Slot) const
{
	return RenderTargets.FindRef(Slot);
}

void URuinViewBase::BeginDestroy()
{
	RemoveFromViewport();
	Widget.Reset();
	TArray<int32> Slots;
	Renderers.GetKeys(Slots);
	for (int32 Slot : Slots)
	{
		ReleaseSlot(Slot);
	}
	Pending.Reset();
	CanvasRenderers.Reset();
	Super::BeginDestroy();
}
