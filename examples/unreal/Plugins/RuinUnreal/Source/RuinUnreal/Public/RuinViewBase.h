// The C++ parent of URuinView, which the Rust crate (../../Rust) declares: the Slate widget that shows the page
// and takes its input, the render targets it draws into, and what hands each frame of Ruin's draw data to the
// render thread (FRuinRenderer, in the RuinRender module).
//
// A game makes a URuinView, opens a page and puts it in the viewport:
//
//     URuinView* View = NewObject<URuinView>(this);
//     View->OpenPage(FPaths::ProjectDir() / TEXT("Pages/demo.html"));
//     View->AddToViewport(GetWorld()->GetGameViewport());
//
// Or in one line, with the game's own object as the page's values and handlers, by their names (Bind):
//
//     URuinViewBase::ShowPage(this, TEXT("Pages/shop.html"), ERuinPage::Menu);

#pragma once

#include "CoreMinimal.h"
#include "GenericPlatform/ICursor.h"
#include "InputCoreTypes.h"
#include "UObject/Object.h"
#include "RuinEnums.h"
#include "RuinViewBase.generated.h"

class FRuinRenderer;
class IRuinCanvasRenderer;
class SRuinView;
class SWidget;
class UGameViewportClient;
class FJsonValue;
class UTexture;
class UTextureRenderTarget2D;
struct FRuinBinding;
struct FRuinFrame;

/** A line for a voice to say; whether it cuts off what's being said; and its language, such as pt-BR, or nothing. */
DECLARE_MULTICAST_DELEGATE_ThreeParams(FRuinSpoken, const FString& /*Text*/, bool /*bInterrupts*/, const FString& /*Language*/);
/** What a page calls when an element with `on:activated="{{buy(item.id)}}"` is activated, with its arguments' values. */
DECLARE_DELEGATE_OneParam(FRuinHandler, const TArray<TSharedPtr<FJsonValue>>&);

/** What a page that ShowPage shows takes from the game. */
UENUM(BlueprintType)
enum class ERuinPage : uint8
{
	/** Shown over the game, which keeps the mouse, the keyboard and the gamepad. */
	Hud,
	/** Shows the cursor, and has the mouse, the keyboard and the gamepad until it's closed: a click beside what it shows is
	 * still the page's. */
	Menu,
	/** Shown over the game as Hud is, and keeps nothing from it, not even a click on what it shows. */
	Watch,
};

/** What a shape on a page is. */
UENUM(BlueprintType)
enum class ERuinShapeKind : uint8
{
	/** A letter, or any other character with an outline. Its units are ems, with y up, from its place on the baseline. */
	Letter,
	/** A box's background, an underline, a caret. Its units are CSS pixels, from its top left corner. */
	Box,
	/** The ring between a box and its padding, in the same units. */
	Border,
	/** A vector path, an svg's or a Lottie animation's, in its own units. */
	Path
};

/** Something the page drew, as a shape and not as pixels: a letter, say. */
USTRUCT(BlueprintType)
struct FRuinShape
{
	GENERATED_BODY()

	/** The element it's in: the nearest `id`, and `tag#id.class`. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FString Id;
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FString Element;
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	ERuinShapeKind Kind = ERuinShapeKind::Letter;
	/** Its place among the page's shapes: what GetOutline takes. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	int32 Index = 0;
	/** Shapes with the same key have the same outline. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	int64 Key = 0;
	/** From its outline's units to the page's CSS pixels: X and Y are where the outline's x and y go, and At is where its
	 * origin is. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FVector2D X = FVector2D(1, 0);
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FVector2D Y = FVector2D(0, 1);
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FVector2D At = FVector2D::ZeroVector;
	/** Its color this frame, sRGB-encoded, with straight alpha. One with a gradient has the average of its stops. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FLinearColor Color = FLinearColor::White;
	/** The part of the page it shows in, when something it's in cuts it off (a list that scrolls). Not valid otherwise. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	FBox2D Clip = FBox2D(ForceInit);

	FVector2D OnPage(const FVector2D& Point) const { return At + X * Point.X + Y * Point.Y; }
};

/** One of an outline's lines: cubic curves, end to end. */
USTRUCT(BlueprintType)
struct FRuinContour
{
	GENERATED_BODY()

	/** Where it starts, then each curve's two middle points and its end. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	TArray<FVector2D> Points;
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	bool bClosed = false;
};

/** The curves around a shape, in its own units: a letter's are ems, with y up. */
USTRUCT(BlueprintType)
struct FRuinOutline
{
	GENERATED_BODY()

	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	TArray<FRuinContour> Contours;
	/** The width of the line drawn along them, or 0 when they're filled: a point is inside where they wind around it. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	float Stroke = 0;
	/** Whether a point is inside only where they wind around it an odd number of times. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	bool bEvenOdd = false;
};

/** A shape with thickness, as triangles (URuinViewBase::MakeSolid). */
USTRUCT(BlueprintType)
struct FRuinSolid
{
	GENERATED_BODY()

	/** Where each corner is: X from 0 at the back to 1 at the front, to scale to any thickness, and Y and Z are the outline's
	 * x and y, in its own units. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	TArray<FVector> Places;
	/** Which way the surface faces at each. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	TArray<FVector> Normals;
	/** Three corners a triangle, in the order that Unreal draws from outside when Z is up. A box's or a path's y goes down, so
	 * placed on a page theirs turn the other way, and so does the scale of what they're placed with: Unreal sees to it. */
	UPROPERTY(BlueprintReadOnly, Category = "Ruin")
	TArray<int32> Triangles;
};

/**
 * One element of a view's page, to keep: see URuinViewBase::Element and Row. It's a name that's looked up each time it's used, so
 * it's still good when the page was opened again, and a row is found wherever its item is by now. What changes it returns false
 * when the page has none, or the view is gone.
 */
struct RUINUNREAL_API FRuinElement
{
	FRuinElement() = default;
	FRuinElement(URuinViewBase* InView, const FString& InName);

	bool Exists() const;
	bool SetText(const FString& Text) const;
	bool SetClass(const FString& Class, bool bOn = true) const;
	bool SetStyle(const FString& Property, const FString& Value) const;
	bool SetAttribute(const FString& Attribute, const FString& Value) const;
	/** Moves the focus to it, as a gamepad or the keyboard would. */
	bool Focus() const;
	/** Where it was drawn in the last frame, in CSS pixels. False when it isn't shown. */
	bool GetRect(FBox2D& OutRect) const;
	bool SetScene(const FString& Markup) const;
	bool SetCamera(const FVector& Eye, const FVector& Target, float Fov) const;
	bool SetSceneProperty(const FString& Node, const FString& Property, const FString& Value) const;
	bool PlaceSceneNode(const FString& Node, const FVector& At, const FVector& Axis, float Degrees, const FVector& Scale) const;
	/** The name of the scene's node drawn at a point of the page. Empty for none. */
	FString SceneNodeAt(float X, float Y) const;

	/** What the view's own methods know it by: its id, or for a row its list's id, a space and its key. */
	const FString& GetName() const { return Name; }

private:
	TWeakObjectPtr<URuinViewBase> View;
	FString Name;
};

UCLASS(Abstract, BlueprintType)
class RUINUNREAL_API URuinViewBase : public UObject
{
	GENERATED_BODY()

public:
	URuinViewBase(const FObjectInitializer& ObjectInitializer);

	// Overridden in Rust (RuinView in ../../Rust/src/lib.rs, which documents each). For keys and a gamepad's buttons, a game
	// calls KeyOrPadInput, below.

	virtual bool OpenPage(const FString& Path) { return false; }
	virtual TArray<uint8> CookPage(const FString& Path) { return {}; }
	virtual FString GatherPage(const FString& Path, const FString& Page) { return FString(); }
	virtual FString GatherWords() { return FString(); }
	virtual uint64 FindElement(const FString& Id) { return 0; }
	virtual bool SetElementText(const FString& Id, const FString& Text) { return false; }
	virtual bool SetElementClass(const FString& Id, const FString& Name, bool bOn) { return false; }
	virtual bool SetElementStyle(const FString& Id, const FString& Property, const FString& Value) { return false; }
	virtual bool SetStylesheet(const FString& Name, const FString& Css) { return false; }
	virtual bool SetElementAttribute(const FString& Id, const FString& Name, const FString& Value) { return false; }
	virtual bool SetElementScene(const FString& Id, const FString& Markup) { return false; }
	virtual bool SetElementCamera(const FString& Id, const FVector& Eye, const FVector& Target, float Fov) { return false; }
	virtual bool SetSceneProperty(const FString& Id, const FString& Node, const FString& Name, const FString& Value) { return false; }
	virtual bool PlaceSceneNode(const FString& Id, const FString& Node, const FVector& At, const FVector& Axis,
		float Degrees, const FVector& Scale) { return false; }
	virtual FString SceneNodeAt(const FString& Id, float X, float Y) { return FString(); }
	virtual bool SetData(const FString& Name, const FString& Json) { return false; }
	virtual FString GetData(const FString& Name) { return FString(); }
	virtual uint64 BoundPage(bool bNewTo) { return 0; }
	virtual uint64 PageAddress() { return 0; }
	virtual void BoundValues(bool bOn) {}
	virtual bool NameHandler(const FString& Name) { return false; }
	virtual bool FocusElement(const FString& Id) { return false; }
	virtual TArray<float> DrawnRect(const FString& Id) { return {}; }
	virtual TArray<float> ShapeNumbers() { return {}; }
	virtual FString ShapeElements() { return FString(); }
	virtual TArray<float> ShapeOutline(int32 Index) { return {}; }
	virtual void DrawControl(const FString& Id, bool bOn) {}
	virtual TArray<float> ControlState(const FString& Id) { return {}; }
	virtual TArray<float> CustomValue(const FString& Id, const FString& Name) { return {}; }
	virtual TArray<float> PageCurve() { return {}; }
	virtual bool PointOn(const FString& Id, float Across, float Down, int32 Phase, int32 Button) { return false; }
	virtual bool SlideControl(const FString& Id, float Share) { return false; }
	virtual bool MoveFocus(int32 Way) { return false; }
	virtual void PlaceControl(const FString& Id, float X, float Y, float Width, float Height) {}
	virtual TArray<float> TrackAt(const TArray<float>& Track, const TArray<float>& Ray) { return {}; }
	virtual void TickView(int32 Width, int32 Height, float Scale, double Time) {}
	virtual bool PointerInput(int32 Phase, float X, float Y, int32 Button) { return false; }
	virtual bool PointerMeets(float X, float Y) { return true; }
	virtual bool TouchInput(int32 Phase, int32 Finger, float X, float Y, float Force) { return false; }
	virtual TArray<float> TouchPad() { return {}; }
	virtual TArray<float> LookedAround() { return {}; }
	/** Whether a finger pressed one of the page's touch controls since the last call: shake the phone a little then. */
	virtual bool TakeTouchTick() { return false; }
	/** Says again what the player is on, for a button that asks "where am I?": OnSpoken has it after the next tick. */
	virtual void ReadFocus() {}
	/** Reads the whole page out from its top, the same way. */
	virtual void ReadPage() {}
	/** Says To in place of Word, one of the voice's own such as "button", for a page in another language. False when it has
	 * no such word. */
	virtual bool SetVoiceWord(const FString& Word, const FString& To) { return false; }
	virtual bool WantsKeys() { return false; }
	virtual bool WheelInput(float Dx, float Dy) { return false; }
	virtual bool KeyInput(const FString& Key, const FString& Character, bool bDown, bool bRepeat, int32 Mods) { return false; }
	virtual bool PadInput(int32 Button, bool bDown) { return false; }
	virtual bool AxisInput(int32 Axis, float Value) { return false; }
	virtual void PadDevice(const FString& Device) {}
	/** Which of ERuinTakes the page keeps. */
	virtual void TakesInput(int32 Which) {}
	/** Presses the button whose `accesskey` this is, whoever has the focus: a key, or with Button from 0 a gamepad's. */
	virtual bool AccessKeyInput(const FString& Key, int32 Button, int32 Mods) { return false; }
	virtual bool TextInput(const FString& Text) { return false; }
	/** Shows Text at the caret of the field being typed in, not typed yet, as an input method composes it, with the part from
	 * Start to End selected. TextInput types it, in its place, and an empty Text takes it back. */
	virtual bool Compose(const FString& Text, int32 Start, int32 End) { return false; }
	/** Where an input method composes: the caret of the field being typed in, as x, y, width and height in CSS pixels. Empty when
	 * there's none, and for a password. */
	virtual TArray<float> TypingAt() { return {}; }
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
	bool InWorld() const { return bInWorld; }
	bool FollowsUserSettings() const { return bFollowUserSettings; }
	float TextFieldsFrom() const { return FieldsFrom; }
	float TextFieldsZoomedFrom() const { return FieldsZoomedFrom; }
	float TextFieldsEm() const { return FieldsEm; }
	bool ReadsAloud() const { return bReadAloud; }
	void Said(const FString& Text, bool bInterrupts, const FString& Language);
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
	/** Through Unreal's file system, which has the game's packed files too. */
	TArray<uint8> ReadFile(const FString& Path);
	uint64 FileTime(const FString& Path);
	bool WatchesFiles() const { return !UE_BUILD_SHIPPING; }
	void PageReloaded() { bReloaded = true; }
	/** The game's localization: see RuinTranslate. */
	uint32 TextRevision();
	FString Language();
	FString Word(const FString& Word);

	// For the game.

	/**
	 * Shows a page over the game whose values and handlers are those of Game, the object that opens it: see Bind. Page is its
	 * file, from the project's folder. It closes with Game or its world, or when Close is called, and nobody has to hold on to
	 * it.
	 * Null, and an error in the log, when there's no such page.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin", meta = (DefaultToSelf = "Game"))
	static URuinViewBase* ShowPage(UObject* Game, const FString& Page, ERuinPage Kind = ERuinPage::Hud);
	/** What the page keeps from the game, from Unreal's own widgets and from the pages behind it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void SetTakes(ERuinTakes InTakes);
	UFUNCTION(BlueprintPure, Category = "Ruin")
	ERuinTakes GetTakes() const { return Takes; }
	/** Takes the page off the screen, and gives the game back the input that a menu took. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void Close();

	/**
	 * Makes an object of the game's this view's values and handlers, by their names: the page's `{{gold}}` is its
	 * UPROPERTY() Gold, or a Blueprint's variable, and `on:activated="{{buy(row)}}"` calls its UFUNCTION() Buy, or a
	 * Blueprint's event. Case and underscores don't count, and neither does the b of bOpen. It's read each frame, so nothing
	 * has to say that it changed. A name it doesn't have is a warning in the log, with its line and what to write.
	 * Null lets go of it. SetData, SetNumber, SetHandler and the like do nothing while a view has an object.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void Bind(UObject* Game);

	/** A frame of the page: what the user did goes to the game, the game's values to the page, and it's laid out and drawn.
	 * What shows the view calls this, and then RunHandlers. */
	void Frame(int32 Width, int32 Height, float Scale, double Time);

	/** Gives the page's markup a number, a text or a yes or no: `{{gold}}`, `{{if gold > 0}}`. See docs/binding.md. */
	bool SetNumber(const FString& Name, double Value);
	bool SetText(const FString& Name, const FString& Value);
	bool SetBool(const FString& Name, bool bValue);
	/** Numbers for `{{for part in parts}}`: each is the row's `{{part}}`. */
	bool SetNumbers(const FString& Name, TConstArrayView<double> Values);
	/** Gives it a list for `{{for item in shop}}`, or a record: a row's `{{item.price}}` is the struct's Price. */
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
	 * changes in it shows on the page at the page's next frame, with its corners, fits and filters. Say ERuinAlpha::Transparent for a
	 * render target with alpha of its own (premultiplied, as Ruin's own is). It stays for the pages opened after this one; null takes it
	 * back. */
	void SetImageTexture(const FString& Src, UTexture* Texture, ERuinAlpha Alpha = ERuinAlpha::Opaque);
	UE_DEPRECATED(5.0, "Say ERuinAlpha::Transparent for true, and ERuinAlpha::Opaque for false.")
	void SetImageTexture(const FString& Src, UTexture* Texture, bool bTransparent) { SetImageTexture(Src, Texture, bTransparent ? ERuinAlpha::Transparent : ERuinAlpha::Opaque); }

	/** Runs Handler when an element calls it: `on:activated="{{buy(item.id)}}"`. It can change anything, the page too.
	 * False for a name markup can't call. */
	bool SetHandler(const FString& Name, FRuinHandler Handler);
	/** While you make the game, a page opens again when you save one of its files, with what the player did on it and the
	 * values from SetData and its kin. Set its elements' texts, classes and the like again here. */
	FSimpleMulticastDelegate OnReloaded;
	/** What a screen reader would say of the page, a line at a time, for a voice of the game's own: see SetReadAloud. */
	FRuinSpoken OnSpoken;
	/** Runs the handlers called since the last time. What ticks the view does this, after each tick. */
	void RunHandlers();

	/** A key, with a gamepad's buttons and sticks among them, by Unreal's names. Returns whether the page took it. */
	bool KeyOrPadInput(const FKey& Key, const FString& Character, ERuinPress Press, int32 Mods);
	UE_DEPRECATED(5.0, "Say ERuinPress::Down, Held or Up in place of the two bools.")
	bool KeyOrPadInput(const FKey& Key, const FString& Character, bool bDown, bool bRepeat, int32 Mods)
	{
		return KeyOrPadInput(Key, Character, !bDown ? ERuinPress::Up : bRepeat ? ERuinPress::Held : ERuinPress::Down, Mods);
	}
	bool StickInput(const FKey& Key, float Value);
	/** Presses the button whose `accesskey` is this key or gamepad button, as `<button accesskey="m pad:select">Map</button>`,
	 * and nothing else. Pages that AddToViewport and ShowPage show hear theirs by themselves; this is for one that's shown another
	 * way. Returns whether the page has one. */
	bool AccessKey(const FKey& Key, int32 Mods = 0);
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

	/** The element with this id, to keep in a variable: `View->Element(TEXT("play")).SetText(TEXT("Resume"))`. The page needn't have it yet. */
	FRuinElement Element(const FString& Id) { return FRuinElement(this, Id); }
	/** The row with this `data-key` in the list whose id is List, wherever its item is by now. */
	FRuinElement Row(const FString& List, const FString& Key) { return FRuinElement(this, List + TEXT(" ") + Key); }
	FRuinElement Row(const FString& List, int64 Key) { return Row(List, LexToString(Key)); }

	/** Where an element was drawn in the last frame, in CSS pixels: something of the game's can go there. False when it isn't shown. */
	bool GetElementRect(const FString& Id, FBox2D& OutRect);

	/** What the page drew in the last frame, as shapes: every letter, box, border and vector path, in order, as they are at
	 * this moment of a transition. Things in the world can be made of them, or follow them. Shadows, pictures, effects and
	 * what's drawn in perspective aren't among them. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	TArray<FRuinShape> GetShapes();
	/** The curves around a shape, by its Index in the last GetShapes. Keep them by its Key: most frames change none. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	FRuinOutline GetOutline(int32 Shape);
	/** A solid thing of an outline: its front, whose edge slopes in by Bevel (in the outline's own units), its back and its
	 * sides. Any thread may call it. It takes up to a few milliseconds for a hundred curves and longer for more, so do it on
	 * one that no frame waits for. An outline with far more in it than a letter or an icon has no triangles. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	static FRuinSolid MakeSolid(const FRuinOutline& Outline, float Bevel);
	/** Where a point of a shape's outline is on the page, in CSS pixels. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	static FVector2D PointOnPage(const FRuinShape& Shape, const FVector2D& Point) { return Shape.OnPage(Point); }

	/** Which text is drawn from its letters' distance fields rather than from masks: from `From` device pixels to the em (48
	 * to begin with, 0 for all of it), or `ZoomedFrom` where it's scaled or turned (20 to begin with), with `Em` texels of a field
	 * to an em (64 to begin with, from 16 to 256). A field serves every size and place, also turned and zoomed, but takes more
	 * memory and longer to make than one size's mask. Fails, changing nothing, for a size less than 0 and an `Em` out of range. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	ERuinChange SetTextFields(float From = 48.0f, float ZoomedFrom = 20.0f, float Em = 64.0f)
	{
		// Written so that a NaN fails too.
		if (!(From >= 0.0f && ZoomedFrom >= 0.0f && Em >= 16.0f && Em <= 256.0f)) { return ERuinChange::Failed; }
		if (From == FieldsFrom && ZoomedFrom == FieldsZoomedFrom && Em == FieldsEm) { return ERuinChange::Unchanged; }
		FieldsFrom = From;
		FieldsZoomedFrom = ZoomedFrom;
		FieldsEm = Em;
		return ERuinChange::Changed;
	}

	/** For a page on something in the world: its texture has mipmaps and is filtered. Choose before the first frame. */
	void SetMipmaps(bool bEnabled) { bMipmaps = bEnabled; }

	/**
	 * Whether the page is told what the player set in their system: less motion (`prefers-reduced-motion`), more contrast,
	 * the text size and the accent color. It is, unless you turn it off, for a game that has settings of its own for them.
	 */
	void SetFollowUserSettings(bool bEnabled) { bFollowUserSettings = bEnabled; }

	/**
	 * Whether OnSpoken is told what to say as the player uses the page: what the focus comes to, what they change and what
	 * the page announces. For a player who has no screen reader. It isn't, unless you turn it on.
	 */
	void SetReadAloud(bool bEnabled) { bReadAloud = bEnabled; }

	/** Game thread only. Set an immutable per-slot renderer snapshot (null removes it). Submitted frames keep
	 * their own reference through graph execution and latest-frame replays. Rebuild mappings after loading a new document.
	 * Slot 0 is the shown page; inspector and selftest slots are independent. */
	void SetCanvasRenderer(int32 Slot, TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> Renderer);
	/** For a page drawn straight into the scene, by its URuinPanelComponent, with no texture of it. Choose before the first frame. */
	void SetInWorld(bool bEnabled)
	{
		SetDirectSlate(bEnabled);
		bInWorld = bEnabled;
	}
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
	/** The viewport it was added to, or none. */
	UGameViewportClient* GetShownIn() const { return ShownIn.Get(); }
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
	bool bInWorld = false;
	ERuinTakes Takes = ERuinTakes::Shown;
	bool bFollowUserSettings = true;
	float FieldsFrom = 48.0f;
	float FieldsZoomedFrom = 20.0f;
	float FieldsEm = 64.0f;
	bool bReadAloud = false;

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

	void FrameBound();
	void WorldGone(UWorld* World, bool bSessionEnded, bool bCleanupResources);
	/** The object the page's values are from. */
	TSharedPtr<FRuinBinding> Binding;

	TMap<FString, FRuinHandler> Handlers;
	TArray<TPair<FString, FString>> Called;
	struct FLine
	{
		FString Text;
		FString Language;
		bool bInterrupts = false;
	};
	TArray<FLine> ToSay;
	bool bReloaded = false;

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
