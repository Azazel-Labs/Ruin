// The C++ parent of URuinView, which the Rust crate (../../Rust) declares: the Slate widget that shows the page
// and takes its input, the render targets it draws into, and what hands each frame of Ruin's draw data to the
// render thread (FRuinRenderer, in the RuinRender module).
//
// A game makes a URuinView, opens a page and puts it in the viewport:
//
//     URuinView* View = NewObject<URuinView>(this);
//     View->OpenPage(FPaths::ProjectDir() / TEXT("Pages/demo.html"));
//     View->AddToViewport(GetWorld()->GetGameViewport());

#pragma once

#include "CoreMinimal.h"
#include "GenericPlatform/ICursor.h"
#include "UObject/Object.h"
#include "RuinViewBase.generated.h"

class FRuinRenderer;
class IRuinCanvasRenderer;
class SRuinView;
class SWidget;
class UGameViewportClient;
class UTextureRenderTarget2D;
struct FRuinFrame;

UCLASS(Abstract, BlueprintType)
class RUINUNREAL_API URuinViewBase : public UObject
{
	GENERATED_BODY()

public:
	URuinViewBase(const FObjectInitializer& ObjectInitializer);

	// Overridden in Rust (RuinView in ../../Rust/src/lib.rs, which documents each).

	virtual bool OpenPage(const FString& Path) { return false; }
	virtual uint64 FindElement(const FString& Id) { return 0; }
	virtual bool SetElementText(const FString& Id, const FString& Text) { return false; }
	virtual bool SetElementClass(const FString& Id, const FString& Name, bool bOn) { return false; }
	virtual bool SetElementAttribute(const FString& Id, const FString& Name, const FString& Value) { return false; }
	virtual void TickView(int32 Width, int32 Height, float Scale, double Time) {}
	virtual bool PointerInput(int32 Phase, float X, float Y, int32 Button) { return false; }
	virtual bool WheelInput(float Dx, float Dy) { return false; }
	virtual bool KeyInput(const FString& Key, const FString& Character, bool bDown, bool bRepeat, int32 Mods) { return false; }
	virtual bool TextInput(const FString& Text) { return false; }
	virtual void FocusChanged(bool bFocused) {}
	virtual FString RunSelftest() { return TEXT("FAIL: no selftest"); }

	// Called by the Rust (the ViewBase trait): one frame of a render core, for a slot's render target.

	void BeginFrame(int32 Slot, int32 Width, int32 Height, TConstArrayView<uint32> Capacities, int32 AtlasSize, int32 AtlasLayers,
		int32 ImageAtlasSize, TConstArrayView<uint32> LayerTargets);
	void WriteBuffer(int32 Buffer, uint32 Offset, TConstArrayView<uint8> Data);
	void WriteTexels(bool bImage, int32 Layer, int32 X, int32 Y, int32 Width, int32 Height, TConstArrayView<uint8> Pixels);
	void SetPasses(TConstArrayView<uint32> Passes);
	void SubmitFrame();
	/** The slot's render target, RGBA (premultiplied, as drawn), rows top to bottom. Waits for the GPU. */
	TArray<uint8> ReadPixels(int32 Slot);
	/** Native selftest: replay this slot at an offset with host clipping into RGBA/BGRA surfaces. */
	bool CheckSurface(int32 Slot);
	/** Native selftest: the real Slate callback ran, directly or with the requested fallback. Waits for render commands. */
	bool CheckDirectPresentation(bool bTextureFallback = false);
	void ReleaseSlot(int32 Slot);
	void SetCursor(int32 Shape);

	// For the game.

	/** Game thread only. Set an immutable per-slot renderer snapshot (null removes it). Submitted frames keep
	 * their own reference through graph execution and latest-frame replays. Rebuild mappings after loading a new document.
	 * Slot 0 is the shown page; inspector and selftest slots are independent. */
	void SetCanvasRenderer(int32 Slot, TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> Renderer);
	/** Choose before the first frame. Direct mode uploads slots 0/1, then draws in Slate's graph on demand.
	 * Texture presentation remains available for world-space materials and captures. */
	void SetDirectSlate(bool bEnabled);
	bool IsDirectSlate() const { return bDirectSlate; }
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> GetRenderer(int32 Slot) const { return Renderers.FindRef(Slot); }
	FIntPoint GetFrameSize(int32 Slot) const { return FrameSizes.FindRef(Slot); }
	/** Lazily allocate a presentation/capture texture. Direct mode normally has none. Game thread only. */
	UTextureRenderTarget2D* PrepareTexture(int32 Slot);

	/** The widget that shows the page (slot 0) and takes its input. */
	TSharedRef<SWidget> TakeWidget();
	/** Shows the page over the game, filling the viewport. */
	void AddToViewport(UGameViewportClient* Viewport, int32 ZOrder = 10);
	void RemoveFromViewport();
	/** The slot's presentation/capture target, if allocated. Ordinary direct Slate drawing needs none. */
	UTextureRenderTarget2D* GetTarget(int32 Slot = 0) const;
	EMouseCursor::Type GetCursor() const { return Cursor; }

	virtual void BeginDestroy() override;

private:
	UPROPERTY(Transient)
	TMap<int32, TObjectPtr<UTextureRenderTarget2D>> RenderTargets;

	/** Each slot's backend, which keeps its buffers and atlases on the GPU. Used on the render thread. */
	TMap<int32, TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe>> Renderers;
	TMap<int32, TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe>> CanvasRenderers;
	TMap<int32, FIntPoint> FrameSizes;
	bool bDirectSlate = false;

	/** The frame being filled, between BeginFrame and SubmitFrame, and its slot. */
	TSharedPtr<FRuinFrame> Pending;
	int32 PendingSlot = 0;

	TSharedPtr<SRuinView> Widget;
	TWeakObjectPtr<UGameViewportClient> ShownIn;
	EMouseCursor::Type Cursor = EMouseCursor::Default;
};
