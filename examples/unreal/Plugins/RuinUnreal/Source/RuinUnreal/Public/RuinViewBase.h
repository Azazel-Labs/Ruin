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
#include "InputCoreTypes.h"
#include "UObject/Object.h"
#include "RuinViewBase.generated.h"

class FRuinRenderer;
class IRuinCanvasRenderer;
class SRuinView;
class SWidget;
class UGameViewportClient;
class FJsonValue;
class UTexture;
class UTextureRenderTarget2D;
struct FRuinFrame;

/** What a page calls when an element with `data-on-activated="buy(item.id)"` is activated, with its arguments' values. */
DECLARE_DELEGATE_OneParam(FRuinHandler, const TArray<TSharedPtr<FJsonValue>>&);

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
	virtual bool SetElementScene(const FString& Id, const FString& Markup) { return false; }
	virtual bool SetElementCamera(const FString& Id, const FVector& Eye, const FVector& Target, float Fov) { return false; }
	virtual bool SetSceneProperty(const FString& Id, const FString& Node, const FString& Name, const FString& Value) { return false; }
	virtual bool PlaceSceneNode(const FString& Id, const FString& Node, const FVector& At, const FVector& Axis,
		float Degrees, const FVector& Scale) { return false; }
	virtual FString SceneNodeAt(const FString& Id, float X, float Y) { return FString(); }
	virtual bool SetData(const FString& Name, const FString& Json) { return false; }
	virtual FString GetData(const FString& Name) { return FString(); }
	virtual bool NameHandler(const FString& Name) { return false; }
	virtual bool FocusElement(const FString& Id) { return false; }
	virtual TArray<float> DrawnRect(const FString& Id) { return {}; }
	virtual void DrawControl(const FString& Id, bool bOn) {}
	virtual TArray<float> ControlState(const FString& Id) { return {}; }
	virtual TArray<float> CustomValue(const FString& Id, const FString& Name) { return {}; }
	virtual bool PointOn(const FString& Id, float Across, float Down, int32 Phase, int32 Button) { return false; }
	virtual bool SlideControl(const FString& Id, float Share) { return false; }
	virtual bool MoveFocus(int32 Way) { return false; }
	virtual void PlaceControl(const FString& Id, float X, float Y, float Width, float Height) {}
	virtual TArray<float> TrackAt(const TArray<float>& Track, const TArray<float>& Ray) { return {}; }
	virtual void TickView(int32 Width, int32 Height, float Scale, double Time) {}
	virtual bool PointerInput(int32 Phase, float X, float Y, int32 Button) { return false; }
	virtual bool TouchInput(int32 Phase, int32 Finger, float X, float Y, float Force) { return false; }
	virtual TArray<float> TouchPad() { return {}; }
	virtual TArray<float> LookedAround() { return {}; }
	/** Whether a finger pressed one of the page's touch controls since the last call: shake the phone a little then. */
	virtual bool TakeTouchTick() { return false; }
	virtual bool WantsKeys() { return false; }
	virtual bool WheelInput(float Dx, float Dy) { return false; }
	virtual bool KeyInput(const FString& Key, const FString& Character, bool bDown, bool bRepeat, int32 Mods) { return false; }
	virtual bool PadInput(int32 Button, bool bDown) { return false; }
	virtual bool AxisInput(int32 Axis, float Value) { return false; }
	virtual void PadDevice(const FString& Device) {}
	virtual bool TextInput(const FString& Text) { return false; }
	virtual void FocusChanged(bool bFocused) {}
	virtual FString RunSelftest() { return TEXT("FAIL: no selftest"); }

	// Called by the Rust (the ViewBase trait): one frame of a render core, for a slot's render target.

	void BeginFrame(int32 Slot, int32 Width, int32 Height, TConstArrayView<uint32> Capacities, int32 AtlasSize, int32 AtlasLayers,
		int32 ImageAtlasSize, TConstArrayView<uint32> LayerTargets);
	void WriteBuffer(int32 Buffer, uint32 Offset, TConstArrayView<uint8> Data);
	void WriteTexels(bool bImage, int32 Layer, int32 X, int32 Y, int32 Width, int32 Height, TConstArrayView<uint8> Pixels);
	void WritePicture(uint32 Id, int32 Width, int32 Height, int32 Format, uint64 Key, TConstArrayView<uint8> Pixels);
	void DropPictures(TConstArrayView<uint32> Ids);
	void WriteViewBuffer(uint32 Buffer, uint32 Size, bool bIndex, uint32 Offset, TConstArrayView<uint8> Data);
	void SetViews(TConstArrayView<uint32> Drops, TConstArrayView<float> Uniforms, TConstArrayView<uint32> Views);
	/** Native selftest: the 3D views the graphics card has drawn for a slot. Waits for render commands. */
	uint32 ViewsDrawn(int32 Slot);
	bool ReadsBlocks();
	FString ImageTextures(bool bAll);
	void TestTexture(const FString& Src, int32 Slot, int32 Width, int32 Height, TConstArrayView<uint8> Pixels);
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
	void HandlerCalled(const FString& Name, const FString& Args);

	// For the game.

	/** Gives the page's markup a number, a text or a yes or no: `{{gold}}`, `data-if="gold > 0"`. See docs/binding.md. */
	bool SetNumber(const FString& Name, double Value);
	bool SetText(const FString& Name, const FString& Value);
	bool SetBool(const FString& Name, bool bValue);
	/** Numbers for `data-for="part in parts"`: each is the row's `{{part}}`. */
	bool SetNumbers(const FString& Name, TConstArrayView<double> Values);
	/** Gives it a list for `data-for="item in shop"`, or a record: a row's `{{item.price}}` is the struct's Price. */
	template <typename StructType>
	bool SetList(const FString& Name, const TArray<StructType>& Rows)
	{
		TArray<const void*> Each;
		for (const StructType& Row : Rows) { Each.Add(&Row); }
		return SetStructs(Name, StructType::StaticStruct(), Each);
	}
	template <typename StructType>
	bool SetRecord(const FString& Name, const StructType& Value) { return SetStruct(Name, StructType::StaticStruct(), &Value); }
	bool SetStructs(const FString& Name, const UStruct* Type, TConstArrayView<const void*> Rows);
	bool SetStruct(const FString& Name, const UStruct* Type, const void* Value);

	/** Draws Texture wherever the page draws the picture Src: an `<img src>`, or a `url()` in its styles. Any 2D texture
	 * does, such as a render target that a scene capture draws into: it's drawn from as it is, never copied, so what
	 * changes in it shows on the page at the page's next frame, with its corners, fits and filters. Say bTransparent for a
	 * render target with alpha of its own (premultiplied, as Ruin's own is). It stays for the pages opened after this one; null takes it
	 * back. */
	void SetImageTexture(const FString& Src, UTexture* Texture, bool bTransparent = false);

	/** Runs Handler when an element calls it: `data-on-activated="buy(item.id)"`. It can change anything, the page too.
	 * False for a name markup can't call. */
	bool SetHandler(const FString& Name, FRuinHandler Handler);
	/** Runs the handlers called since the last time. What ticks the view does this, after each tick. */
	void RunHandlers();

	/** A key, with a gamepad's buttons and sticks among them, by Unreal's names. Returns whether the page took it. */
	bool KeyOrPadInput(const FKey& Key, const FString& Character, bool bDown, bool bRepeat, int32 Mods);
	bool StickInput(const FKey& Key, float Value);
	/**
	 * The player has a gamepad in their hands, for a page that isn't sent all they press on it: a HUD, or a menu whose game
	 * keeps some buttons for itself. Its pictures of buttons (`pad:south`) are that gamepad's until the page gets a key or
	 * the mouse. Device is a name for it, "DualSense" say; without one it's the gamepad Unreal had input from last.
	 */
	void UseGamepad(const FString& Device = FString());

	/**
	 * Whether the page's touch controls (`touch-control="left-stick"`, see docs/touch-controls.md) are a gamepad to the game,
	 * so that its input mappings hear them as they do any other's. The page itself doesn't: its focus stays where it is.
	 */
	void SetTouchGamepad(bool bEnabled) { bTouchGamepad = bEnabled; }
	/** How far fingers moved on the page's `look` controls since the last call, right and down, in Slate's units: turn the
	 * camera by it, however long the frame was. */
	FVector2D TakeLook();
	/** Tells the game what changed on the touch controls. What ticks the view does this, after each tick. */
	void PlayTouch();
	/** Whether the gamepad button or stick being told now is a touch control's, for a page to leave to the game. */
	static bool IsPlayingTouch();

	/** Where an element was drawn in the last frame, in CSS pixels: something of the game's can go there. False when it isn't shown. */
	bool GetElementRect(const FString& Id, FBox2D& OutRect);

	/** For a page on something in the world: its texture has mipmaps and is filtered. Choose before the first frame. */
	void SetMipmaps(bool bEnabled) { bMipmaps = bEnabled; }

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
	bool bMipmaps = false;

	/** The game's textures by the page's names for them; what the page was told of each, and its key in a frame. */
	UPROPERTY(Transient)
	TMap<FString, TObjectPtr<UTexture>> GivenTextures;
	struct FGiven
	{
		uint64 Key = 0;
		bool bTransparent = false;
		FString Told;
	};
	TMap<FString, FGiven> Given;
	TArray<FString> TakenBack;
	uint64 LastKey = 0;

	TMap<FString, FRuinHandler> Handlers;
	TArray<TPair<FString, FString>> Called;

	void SendTouchPad(uint32 Held, const FVector2D& Left, const FVector2D& Right);
	bool bTouchGamepad = true;
	/** What the game was told of the touch controls: a bit for each button, and whether each stick is off its middle. */
	uint32 TouchHeld = 0;
	bool bTouchSticks[2] = { false, false };

	/** The frame being filled, between BeginFrame and SubmitFrame, and its slot. */
	TSharedPtr<FRuinFrame> Pending;
	int32 PendingSlot = 0;

	TSharedPtr<SRuinView> Widget;
	TWeakObjectPtr<UGameViewportClient> ShownIn;
	EMouseCursor::Type Cursor = EMouseCursor::Default;
};
