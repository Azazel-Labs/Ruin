// Shared effect-shape drawing inside the page's ordered render graph.
#pragma once
#include "SprigRenderer.h"

struct FSprigEffect
{
	uint32 First;
	uint32 Count;
	uint32 GlobalsOffset;
	FIntRect Scissor;
};

void AddSprigEffectPass(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, FRDGBufferRef Instances,
	FRDGBufferRef Globals, const FSprigEffect& Draw, const FVector4f& SurfaceTransform, const FVector2f& SurfaceOrigin);
