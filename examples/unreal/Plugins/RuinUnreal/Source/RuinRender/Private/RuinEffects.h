// Shared effect-shape drawing inside the page's ordered render graph.
#pragma once
#include "RuinRenderer.h"

struct FRuinEffect
{
	uint32 First;
	uint32 Count;
	uint32 GlobalsOffset;
	FIntRect Scissor;
};

void AddRuinEffectPass(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, FRDGBufferRef Instances,
	FRDGBufferRef Globals, const FRuinEffect& Draw, const FVector4f& SurfaceTransform, const FVector2f& SurfaceOrigin);
