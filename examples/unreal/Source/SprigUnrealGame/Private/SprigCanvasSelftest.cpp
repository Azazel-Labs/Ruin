// Replacing game-thread callbacks must not invalidate snapshots already queued to the render thread.
#include "SprigCanvasSelftest.h"
#include "SprigDemoCanvas.h"
#include "Ferreal/SprigView.h"
#include <atomic>

namespace
{
	struct FCounts
	{
		std::atomic<int32> Draws[2] = {};
		std::atomic<int32> Destroyed = 0;
	};
	class FTrackedCanvas final : public ISprigCanvasRenderer
	{
	public:
		FTrackedCanvas(TSharedRef<FCounts, ESPMode::ThreadSafe> InCounts, int32 InIndex, uint64 Node)
			: Counts(InCounts), Index(InIndex), Pattern(MakeSprigDemoCanvasRenderer(Node)) {}
		virtual ~FTrackedCanvas() override { ++Counts->Destroyed; }
		virtual bool Draw(FRDGBuilder& Graph, FRDGTextureRef Target, const FSprigCanvasPlace& Place) const override
		{
			++Counts->Draws[Index];
			return Pattern->Draw(Graph, Target, Place);
		}
	private:
		TSharedRef<FCounts, ESPMode::ThreadSafe> Counts;
		int32 Index;
		TSharedPtr<const ISprigCanvasRenderer, ESPMode::ThreadSafe> Pattern;
	};
}

bool CheckSprigCanvasLifetime(USprigView* View)
{
	const uint64 Node = View->FindElement(TEXT("engine"));
	auto Counts = MakeShared<FCounts, ESPMode::ThreadSafe>();
	for (int32 I = 0; I < 2; ++I)
	{
		// Only the view and the submitted frame retain this callback; the local reference is transferred.
		View->SetCanvasRenderer(0, MakeShared<FTrackedCanvas, ESPMode::ThreadSafe>(Counts, I, Node));
		View->TickView(1280, 720, 1.0f, 2.0 + I * .1);
		if (View->IsDirectSlate()) { View->ReadPixels(0); }
	}
	View->SetCanvasRenderer(0, MakeSprigDemoCanvasRenderer(Node));
	// A renderer retains the latest frame for Slate replays. Replace that frame before testing retirement.
	View->TickView(1280, 720, 1.0f, 2.2);
	const bool bDrawn = !View->ReadPixels(0).IsEmpty(); // drains both submitted frames
	return bDrawn && Counts->Draws[0] == 1 && Counts->Draws[1] == 1 && Counts->Destroyed == 2;
}
