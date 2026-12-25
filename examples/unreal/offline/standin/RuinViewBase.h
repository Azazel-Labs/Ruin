// URuinViewBase without the engine's object system: the part of it that hands Ruin's frames to FRuinRenderer, for
// Host.cpp and for RuinSurfaceSelftest.cpp, which is the plugin's own.
#pragma once
#include "UnrealStandIn.h"
#include "RuinRenderer.h"

class URuinViewBase
{
public:
	TSharedPtr<FRuinRenderer> GetRenderer(int32 Slot) const { return Renderers.FindRef(Slot); }
	FIntPoint GetFrameSize(int32 Slot) const { return FrameSizes.FindRef(Slot); }
	bool IsDirectSlate() const { return false; }
	FRHITexture* GetTarget(int32 Slot) const { return Targets.FindRef(Slot); }
	TArray<uint8> ReadPixels(int32 Slot);
	bool CheckSurface(int32 Slot);
	bool CheckDirectPresentation(bool bTextureFallback);

	TMap<int32, TSharedPtr<FRuinRenderer>> Renderers;
	TMap<int32, FIntPoint> FrameSizes;
	TMap<int32, FTextureRHIRef> Targets;
};
