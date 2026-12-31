// A page's 3D views drawn by the graphics card, each into the texture the page shows it from: ruin.h's "3D views on the
// backend's GPU", as passes of the render graph.
#pragma once
#include "RuinRenderer.h"

/** A view to draw, as FRuinViewFrame::Passes holds it, with its draws. */
struct FRuinViewPass
{
	/** The picture it's drawn into. */
	uint32 Picture = 0;
	FIntPoint Extent = FIntPoint(1, 1);
	uint32 Samples = 1;
	struct FCall
	{
		uint32 Pipeline;
		/** Which of the frame's uniforms it's drawn with. */
		uint32 Uniforms;
		uint32 Vertices, VerticesAt;
		/** The instances' buffer, or 0 when it has none. */
		uint32 Instances, InstancesAt, InstanceCount;
		uint32 Indices, FirstIndex, IndexCount;
	};
	TArray<FCall> Calls;
	/** What says where its solids end, for the lines they hide: drawn before the others, into depth alone. */
	TArray<FCall> FarCalls;

	/** How many samples a pixel it's drawn with. Every graphics card Unreal draws on has 1 and 4 for its formats. */
	uint8 TargetSamples() const { return Samples >= 4 ? 4 : 1; }
	/** What its picture has to be made as: resolved into from more samples, or drawn into. Unreal refuses one that's both. */
	ETextureCreateFlags TargetFlag() const { return TargetSamples() > 1 ? TexCreate_ResolveTargetable : TexCreate_RenderTargetable; }
};

/** The views to draw of Frame: none when it doesn't parse. */
TArray<FRuinViewPass> ReadRuinViews(const FRuinViewFrame& Frame);

/** Lets go of the buffers of Buffers nothing draws with any more, makes the new ones and copies what changed. The graph owns Frame. */
void AddRuinViewCopies(FRDGBuilder& GraphBuilder, const FRuinViewFrame& Frame, FRuinViewBuffers& Buffers);

/** The pass that draws View into Target, a texture of its size with its TargetFlag: cleared to transparent, with depth of its own. The graph owns Frame. */
void AddRuinViewPass(FRDGBuilder& GraphBuilder, const FRuinViewFrame& Frame, const FRuinViewBuffers& Buffers,
	FRuinViewPass&& View, FRDGTextureRef Target);
