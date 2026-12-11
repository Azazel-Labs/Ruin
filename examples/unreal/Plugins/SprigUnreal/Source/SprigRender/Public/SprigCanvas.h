// Native engine drawing inside a Sprig canvas, between the page's ordered passes.
#pragma once
#include "CoreMinimal.h"
#include "RenderGraphDefinitions.h"

/** Owned placement data copied from RenderCore::host_place; coordinates are target pixels. */
struct FSprigCanvasPlace
{
	/** Generational node ID, scoped to the document. Resolve markup IDs with USprigView::FindElement. */
	uint64 Node = 0;
	FIntPoint TargetSize;
	/** Page pixel at the target's top-left. */
	FVector2f Origin;
	/** Content box: x, y, width, height. Use as the viewport when drawing normalized canvas geometry. */
	FVector4f Rect;
	/** Top-left, top-right, bottom-right, bottom-left; Sprig applies rounded coverage when compositing. */
	FVector4f Radii;
	/** Only these target pixels may be changed. */
	FIntRect Scissor;
};

/**
 * An immutable, thread-safe rendering snapshot. Called on Unreal's render thread while building the graph.
 * Add passes that LOAD Target and write premultiplied sRGB-encoded color inside Place.Scissor. The host owns
 * depth, antialiasing and any extra resources. Sprig performs the page's masks, opacity, filters and composition.
 * Do not access UObjects, a live Document, or game-thread state here. Capture owned snapshots/RHI references.
 * Any data used by deferred graph lambdas must be copied or owned through graph execution, never borrowed from
 * this call's Place. The frame keeps this renderer alive through graph execution, including after replacement.
 */
class SPRIGRENDER_API ISprigCanvasRenderer
{
public:
	virtual ~ISprigCanvasRenderer() = default;
	/** True when handled. False reports a missing canvas implementation; true may deliberately draw nothing. */
	virtual bool Draw(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, const FSprigCanvasPlace& Place) const = 0;
};
