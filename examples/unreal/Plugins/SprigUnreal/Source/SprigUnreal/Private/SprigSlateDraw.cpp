#include "SprigSlateDraw.h"
#include "SprigRenderer.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "TextureResource.h"
#include "Engine/TextureRenderTarget2D.h"
#include "RenderDeferredCleanup.h"
#include "RenderingThread.h"
#include "UObject/StrongObjectPtr.h"

class FSprigSlateDraw final : public ICustomSlateElement
{
public:
	TSharedPtr<FSprigRenderer, ESPMode::ThreadSafe> Renderer;
	FVector2f Origin;
	FSlateRect Clip;
	FTextureRenderTargetResource* TextureFallback = nullptr;

	virtual void Draw_RenderThread(FRDGBuilder& Graph, const FDrawPassInputs& Inputs) override
	{
		auto Draw = [&](FRDGTextureRef Into, const FSprigSurface& Surface)
		{
			const uint32 Before = Renderer->Unsupported();
			Renderer->Draw(Graph, Into, Surface);
			if (Before == 0 && Renderer->Unsupported() > 0)
			{
				UE_LOG(LogTemp, Warning, TEXT("Sprig: a host canvas has no renderer, or its renderer declined the draw"));
			}
		};
		if (TextureFallback)
		{
			auto* Into = RegisterExternalTexture(Graph, TextureFallback->GetRenderTargetTexture(), TEXT("Sprig.SlateFallback"));
			Draw(Into, {});
			return;
		}
		if (!Inputs.OutputTexture) { return; }
		const FIntPoint Extent = Inputs.OutputTexture->Desc.Extent;
		// The same element projection as Slate, including its offscreen/window offset. Positions received
		// from OnPaint are Slate element coordinates, not desktop coordinates or a guessed viewport origin.
		auto Pixel = [&](FVector2f At)
		{
			const FVector4f P = Inputs.ElementsMatrix.TransformFVector4(FVector4f(At.X + Inputs.ElementsOffset.X, At.Y + Inputs.ElementsOffset.Y, 0, 1));
			return FVector2f((P.X / P.W + 1) * .5f * Extent.X, (1 - P.Y / P.W) * .5f * Extent.Y);
		};
		const FVector2f At = Pixel(Origin);
		const FVector2f Min = Pixel(FVector2f(Clip.Left, Clip.Top));
		const FVector2f Max = Pixel(FVector2f(Clip.Right, Clip.Bottom));
		FSprigSurface Surface;
		Surface.Origin = FIntPoint(FMath::RoundToInt(At.X), FMath::RoundToInt(At.Y));
		Surface.Clip = FIntRect(FMath::RoundToInt(Min.X), FMath::RoundToInt(Min.Y), FMath::RoundToInt(Max.X), FMath::RoundToInt(Max.Y));
		Surface.bClear = false;
		Draw(Inputs.OutputTexture, Surface);
	}
};

/** Slate stores a weak drawer in its element and a raw pointer in its render batch. Retain each immutable
 * request until the engine's render-fenced cleanup, including requests culled before their draw callback.
 * The widget is volatile, so no cached element can replay this request after that fence. */
class FSprigSlateLifetime final : public FDeferredCleanupInterface
{
public:
	FSprigSlateLifetime(TSharedRef<ICustomSlateElement, ESPMode::ThreadSafe> InDraw, UTextureRenderTarget2D* Texture)
		: Draw(InDraw), TextureOwner(Texture) {}
	virtual ~FSprigSlateLifetime() override
	{
		// The final renderer/GPU-resource reference must also be released on the render thread.
		ENQUEUE_RENDER_COMMAND(SprigRetireDraw)([Retired = MoveTemp(Draw)](FRHICommandListImmediate&) mutable { Retired.Reset(); });
	}
private:
	TSharedPtr<ICustomSlateElement, ESPMode::ThreadSafe> Draw;
	TStrongObjectPtr<UTextureRenderTarget2D> TextureOwner;
};

TSharedRef<ICustomSlateElement, ESPMode::ThreadSafe> MakeSprigSlateDraw(
	TSharedPtr<FSprigRenderer, ESPMode::ThreadSafe> Renderer, FVector2f Origin, FSlateRect Clip,
	UTextureRenderTarget2D* TextureFallback)
{
	auto Draw = MakeShared<FSprigSlateDraw, ESPMode::ThreadSafe>();
	Draw->Renderer = MoveTemp(Renderer);
	Draw->Origin = Origin;
	Draw->Clip = Clip;
	Draw->TextureFallback = TextureFallback ? TextureFallback->GameThread_GetRenderTargetResource() : nullptr;
	BeginCleanup(new FSprigSlateLifetime(Draw, TextureFallback));
	return Draw;
}
