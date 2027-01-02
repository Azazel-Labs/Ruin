// Which views the renderer found a panel in, for RuinWorldDraw.cpp, which draws it into them after everything else.

#pragma once

#include "CoreMinimal.h"

class FSceneView;

struct FRuinPanelSeen
{
	/** Any thread that gathers meshes. */
	void Add(const FSceneView* View)
	{
		FScopeLock Locked(&Lock);
		if (Frame != GFrameNumberRenderThread)
		{
			Frame = GFrameNumberRenderThread;
			Views.Reset();
		}
		Views.AddUnique(View);
	}

	bool IsIn(const FSceneView& View)
	{
		FScopeLock Locked(&Lock);
		return Frame == GFrameNumberRenderThread && Views.Contains(&View);
	}

private:
	FCriticalSection Lock;
	uint32 Frame = 0;
	TArray<const FSceneView*, TInlineAllocator<4>> Views;
};
