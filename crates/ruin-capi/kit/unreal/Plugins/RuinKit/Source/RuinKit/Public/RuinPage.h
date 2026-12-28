// A page of Ruin's in Unreal, through Ruin's C API: C++ alone, with nothing of Ruin but its header and a library that
// someone built for the platform. SRuinPage shows one on the screen.
//
// It lives on the game thread. What the render thread gets is a copy of each frame's changes, in order, so nothing of the
// page's is ever used from both. The page opens no file: its style sheets, pictures and fonts come from FFiles.

#pragma once

#include "CoreMinimal.h"
#include "UObject/StrongObjectPtr.h"

class FRuinRenderer;
class IRuinCanvasRenderer;
class UObject;
class UTexture;
class UTextureRenderTarget2D;
struct FRuinBinding;
struct RuinCore;
struct RuinDocument;
struct RuinResponse;

/** A button or link was pressed, by its id: what that does is the game's. The player is 1 to 8. */
DECLARE_MULTICAST_DELEGATE_TwoParams(FRuinActivated, int32 /*Player*/, const FString& /*Id*/);

class RUINKIT_API FRuinPage : public TSharedFromThis<FRuinPage>
{
public:
	/** Finds a file that the page names, as it writes the name, wherever the game keeps its own. False when there's none. */
	using FFiles = TFunction<bool(const FString& Name, TArray<uint8>& Bytes)>;

	/** Opens a page from its markup. Null when the library isn't this plugin's, which the log explains. */
	static TSharedPtr<FRuinPage> FromMemory(const FString& Html, const FFiles& Files, TConstArrayView<uint8> Cooked = {});
	/** Cooks the page, for the game's own build to keep: FromMemory given these bytes, with the same Html and style sheets, opens
	 * it without parsing them. Another build of Ruin's aren't used, so cook again whenever the game is packaged. */
	TArray<uint8> Cook();
	/** Whether the page came from what was cooked, and not from its markup. */
	bool WasCooked() const;
	~FRuinPage();
	FRuinPage(const FRuinPage&) = delete;
	FRuinPage& operator=(const FRuinPage&) = delete;

	/**
	 * Brings the page up to Seconds on its own clock, for a target Size pixels big at Scale pixels to a CSS pixel, and has
	 * the render thread draw what changed. A paused game passes the same time again. False when the page couldn't be laid
	 * out, which the log explains; the texture then shows the last frame.
	 */
	bool Update(FIntPoint Size, float Scale, double Seconds);
	/** What the page is drawn into: premultiplied, sRGB-encoded and not marked so. Null before the first update. */
	UTextureRenderTarget2D* GetTexture() const { return Target.Get(); }

	/**
	 * Has the page show the object's UPROPERTY()s and call its UFUNCTION()s, or a Blueprint's variables, functions and
	 * events, by their names: `{{gold}}`, `data-for="item, row in items"`, `data-on-activated="buy(row)"`. Nothing is
	 * registered, and nothing has to say that it changed: Update sets what was typed, calls what was pressed, then reads what
	 * the page shows. Once the object is gone, the page keeps what it showed last. The log has each name that the class
	 * doesn't, and what to write. A page has one object: open another page for another. False when it has one already.
	 */
	bool Bind(UObject* Game);

	/** Changes the text of the element with an id. False when there's none. */
	bool SetText(const FString& Id, const FString& Text);
	/** Adds a class to the element with an id, or takes it off. False when there's none. */
	bool SetClass(const FString& Id, const FString& Class, bool bOn);
	/** Lets the page's styles draw Ruin's lightning as `effect: Name`. An effect of the game's own is registered likewise. */
	bool AddLightning(const FString& Name = TEXT("lightning"));
	/** What's in a field. */
	FString GetValue(const FString& Id) const;
	/** What's wrong with the page, for people: empty when nothing is. */
	FString GetDiagnostics() const;
	/**
	 * Has every picture named Src draw from a texture of the game's, which is never copied: what the game draws into it
	 * shows. Reference is for tests, what's in it for Ruin's CPU renderer, as many pixels as the texture has.
	 */
	void SetImageTexture(const FString& Src, UTexture* Texture, TConstArrayView<FColor> Reference = {});
	/** Draws the page's `canvas` elements (RuinCanvas.h). */
	void SetCanvasRenderer(TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> Renderer);

	FRuinActivated OnActivated;

	// Input, each from a player, 1 to 8. True when the page took it: pass on what it didn't to the game.

	/** One player's input stays out of the others' parts of the page (its `player` attribute), as in a split-screen game. */
	void KeepPlayersApart();
	bool Focus(int32 Player, const FString& Id);
	bool HasFocus(int32 Player, const FString& Id) const;
	/** What a key or a button did. Held is a key that the system's key repeat sent again: a button that says so does nothing. */
	enum class EPress : uint8 { Up, Down, Held };
	/** An Unreal key or gamepad button. Character is what the key types on its layout, or empty. */
	bool Key(int32 Player, const FKey& Key, const FString& Character, EPress Press, const FModifierKeysState& Mods);
	UE_DEPRECATED(5.0, "Say EPress::Down, Held or Up in place of the two bools.")
	bool Key(int32 Player, const FKey& InKey, const FString& Character, bool bDown, bool bRepeat, const FModifierKeysState& Mods)
	{
		return Key(Player, InKey, Character, !bDown ? EPress::Up : bRepeat ? EPress::Held : EPress::Down, Mods);
	}
	/** An Unreal gamepad axis. */
	bool Axis(int32 Player, const FKey& Key, float Value);
	/** What a key typed, or an input method committed. */
	bool Text(int32 Player, const FString& Text);
	/** What an input method is still composing, shown at the caret. Empty takes it back, and Text commits it. */
	bool Compose(int32 Player, const FString& Text);
	/** In the page's pixels. Buttons are 0 the left, 1 the right, 2 the middle one, 3 and 4 the thumb's. */
	bool PointerMove(int32 Player, FVector2f At);
	bool PointerButton(int32 Player, FVector2f At, int32 Button, EPress Press);
	UE_DEPRECATED(5.0, "Say EPress::Down for true, and EPress::Up for false.")
	bool PointerButton(int32 Player, FVector2f At, int32 Button, bool bDown) { return PointerButton(Player, At, Button, bDown ? EPress::Down : EPress::Up); }
	void PointerLeave(int32 Player);
	/** In notches, down and right positive. */
	bool Wheel(int32 Player, FVector2f Notches);
	/** The player's window, or their gamepad, went: what they held is let go, and presses nothing. */
	void LetGo(int32 Player);
	/** The player has a gamepad, for the pictures of its buttons. Name is Unreal's for it: without one, it's any gamepad. */
	void GamepadConnected(int32 Player, const FString& Name = FString());
	/** They have none now. */
	void GamepadDisconnected(int32 Player);
	UE_DEPRECATED(5.0, "Say GamepadConnected for true, and GamepadDisconnected for false.")
	void SetGamepad(int32 Player, bool bHas, const FString& Name = FString())
	{
		if (bHas) { GamepadConnected(Player, Name); }
		else { GamepadDisconnected(Player); }
	}
	/**
	 * Whether the player is typing into a field, for a console that has a keyboard of its own to show, and what's in it.
	 * When that keyboard closes, CommitField puts what it says there, and ESubmit::Yes presses Enter too.
	 */
	enum class ESubmit : uint8 { No, Yes };
	bool IsTyping(int32 Player, FString& OutValue);
	bool CommitField(int32 Player, const FString& Value, ESubmit Submit);
	UE_DEPRECATED(5.0, "Say ESubmit::Yes for true, and ESubmit::No for false.")
	bool CommitField(int32 Player, const FString& Value, bool bSubmit) { return CommitField(Player, Value, bSubmit ? ESubmit::Yes : ESubmit::No); }

	/** Forgets all that's on the GPU, as when it was lost. The page itself stays, and the next update draws it whole. */
	void ForgetGpu();

	/** For tests: the last frame's bytes sent to the GPU. */
	uint64 GetUploaded() const { return Uploaded; }
	/** For tests: the layers of the texture that glyphs and shapes are kept in. */
	uint32 GetAtlasLayers() const { return AtlasLayers; }
	/** For tests: whether the last update had anything for the render thread to do. */
	bool HasDrawn() const { return bDrawn; }
	/** For tests: the texture's pixels, once the GPU is done with them. */
	TArray<FColor> ReadPixels() const;
	/** For tests: the same frame as Ruin's own CPU renderer draws it. */
	TArray<FColor> DrawOnCpu(FIntPoint& OutSize) const;

private:
	explicit FRuinPage(RuinDocument* InDocument);
	uint64 Node(const FString& Id) const;
	void As(int32 Player) const;
	bool Took(int32 Player, const RuinResponse& Response);
	void PrepareTarget(FIntPoint Size);
	void Describe(const FString& Src, UTexture* Texture, uint64 Key);

	RuinDocument* Document = nullptr;
	TSharedPtr<FRuinBinding> Binding;
	RuinCore* Core = nullptr;
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> Renderer;
	TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> Canvases;
	TStrongObjectPtr<UTextureRenderTarget2D> Target;

	/** A texture of the game's that pictures draw from. */
	struct FGiven
	{
		TStrongObjectPtr<UTexture> Texture;
		uint64 Key = 0;
		/** What the page was last told of it. */
		FIntPoint Size = FIntPoint::ZeroValue;
		int32 Levels = 0;
		TArray<uint8> Reference;
	};
	TMap<FString, FGiven> Given;
	uint64 LastKey = 0;

	/** The passes last drawn: with nothing new to upload and these again, there's nothing to draw. */
	TArray<uint32> LastPasses;
	uint64 Uploaded = 0;
	uint32 AtlasLayers = 0;
	bool bDrawn = false;
};
