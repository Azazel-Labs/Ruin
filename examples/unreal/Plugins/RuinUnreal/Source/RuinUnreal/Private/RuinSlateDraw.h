#pragma once
#include "CoreMinimal.h"
#include "Rendering/RenderingCommon.h"
#include "Layout/SlateRect.h"

class FRuinRenderer;
class UTextureRenderTarget2D;

/** Immutable paint request. Renderer state is read only on the render thread, after ordered uploads. */
TSharedRef<ICustomSlateElement, ESPMode::ThreadSafe> MakeRuinSlateDraw(
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> Renderer, FVector2f Origin, FSlateRect Clip,
	UTextureRenderTarget2D* TextureFallback = nullptr);
