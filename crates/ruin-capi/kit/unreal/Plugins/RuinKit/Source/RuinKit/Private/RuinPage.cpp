#include "RuinPage.h"

#include "Engine/Texture2D.h"
#include "Engine/TextureRenderTarget2D.h"
#include "InputCoreTypes.h"
#include "GenericPlatform/GenericApplication.h"
#include "MaterialValueType.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "RenderingThread.h"
#include "TextureResource.h"

#include "RuinByName.h"
#include "RuinCoreFrame.h"
#include "RuinKeys.h"
#include "RuinRenderer.h"

THIRD_PARTY_INCLUDES_START
#include "ruin.h"
THIRD_PARTY_INCLUDES_END

DEFINE_LOG_CATEGORY_STATIC(LogRuinKit, Log, All);

namespace
{
	/** Text as the C API takes it, for the length of a call. */
	struct FUtf8
	{
		explicit FUtf8(const FString& Text) : Bytes(*Text) {}
		const char* Data() const { return reinterpret_cast<const char*>(Bytes.Get()); }
		size_t Len() const { return Bytes.Length(); }
		RuinStr Str() const { return { Data(), Len() }; }
		FTCHARToUTF8 Bytes;
	};

	FString Taken(RuinStr Text)
	{
		return Text.ptr ? FString(FUTF8ToTCHAR(Text.ptr, int32(Text.len))) : FString();
	}

	/** Logs why a call failed. True when it didn't. */
	bool Worked(RuinStatus Status, const TCHAR* What)
	{
		if (Status == RUIN_OK) { return true; }
		UE_LOG(LogRuinKit, Error, TEXT("Ruin: %s: %s"), What, *Taken(ruin_last_error()));
		return false;
	}

	/** Logs why a setter failed. True when it didn't, whether or not it changed anything. */
	bool IsSet(RuinChange Change, const TCHAR* What)
	{
		if (Change != RUIN_CHANGE_FAILED) { return true; }
		UE_LOG(LogRuinKit, Error, TEXT("Ruin: %s: %s"), What, *Taken(ruin_last_error()));
		return false;
	}
}

/** An object of the game's, and the page's names that are found in it. */
struct FRuinBinding
{
	FRuinBinding(UObject* InGame, RuinDocument* Page)
		: Game(InGame)
		, Reflection(InGame->GetClass())
		, Names(Reflection, Page, ruin::Object{ static_cast<const UStruct*>(InGame->GetClass()), InGame, true },
			[](const std::string& Problem) { UE_LOG(LogRuinKit, Warning, TEXT("Ruin: %s"), UTF8_TO_TCHAR(Problem.c_str())); })
	{
	}

	TWeakObjectPtr<UObject> Game;
	FRuinReflection Reflection;
	ruin::ByName Names;
};

TSharedPtr<FRuinPage> FRuinPage::FromMemory(const FString& Html, const FFiles& Files, TConstArrayView<uint8> Cooked)
{
	check(IsInGameThread());
	if (const TCHAR* Why = WhyNoRuin())
	{
		UE_LOG(LogRuinKit, Error, TEXT("Ruin: %s"), Why);
		return nullptr;
	}
	const FUtf8 Markup(Html);
	RuinDocument* Made = ruin_document_from_cooked(Markup.Data(), Markup.Len(), Cooked.GetData(), Cooked.Num());
	if (!Made)
	{
		UE_LOG(LogRuinKit, Error, TEXT("Ruin: couldn't open the page: %s"), *Taken(ruin_last_error()));
		return nullptr;
	}
	// A style sheet or an animation can name more files: ask until there's none left.
	RuinStr Wanted = {};
	for (uint32 Kind; (Kind = ruin_document_wanted_file(Made, &Wanted)) != RUIN_FILE_NONE;)
	{
		const FString Name = Taken(Wanted);
		const FUtf8 Named(Name);
		TArray<uint8> Bytes;
		if (Files && Files(Name, Bytes))
		{
			Worked(ruin_document_load_file(Made, Kind, Named.Data(), Named.Len(), Bytes.GetData(), Bytes.Num()), *Name);
		}
		else
		{
			ruin_document_file_failed(Made, Kind, Named.Data(), Named.Len(), "the game has no such file", RUIN_NUL);
		}
	}
	TSharedPtr<FRuinPage> Page = MakeShareable(new FRuinPage(Made));
	if (const FString Problems = Page->GetDiagnostics(); !Problems.IsEmpty())
	{
		UE_LOG(LogRuinKit, Warning, TEXT("Ruin: the page has problems:\n%s"), *Problems);
	}
	return Page;
}

TArray<uint8> FRuinPage::Cook()
{
	check(IsInGameThread());
	RuinBytes Cooked;
	if (ruin_document_cook(Document, &Cooked) != RUIN_OK) { return {}; }
	return TArray<uint8>(Cooked.data, int32(Cooked.len));
}

bool FRuinPage::WasCooked() const
{
	check(IsInGameThread());
	return ruin_document_was_cooked(Document);
}

FRuinPage::FRuinPage(RuinDocument* InDocument)
	: Document(InDocument)
{
}

FRuinPage::~FRuinPage()
{
	check(IsInGameThread());
	ForgetGpu();
	Binding.Reset();
	ruin_document_free(Document);
}

void FRuinPage::ForgetGpu()
{
	ruin_core_free(Core);
	Core = nullptr;
	LastPasses.Reset();
	if (Renderer)
	{
		// Its buffers go on the render thread, after the frames that use them.
		ENQUEUE_RENDER_COMMAND(RuinKitForget)([Old = MoveTemp(Renderer)](FRHICommandListImmediate&) mutable { Old.Reset(); });
	}
	Renderer.Reset();
}

void FRuinPage::PrepareTarget(FIntPoint Size)
{
	if (!Target)
	{
		UTextureRenderTarget2D* Made = NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient);
		Made->ClearColor = FLinearColor::Transparent;
		Made->Filter = TF_Nearest;
		Made->LODGroup = TEXTUREGROUP_RenderTarget;
		Made->AddressX = TA_Clamp;
		Made->AddressY = TA_Clamp;
		// Not sRGB: Ruin blends sRGB-encoded values, as browsers do, so the hardware mustn't convert.
		Made->InitCustomFormat(Size.X, Size.Y, PF_R8G8B8A8, true);
		Target.Reset(Made);
	}
	else if (Target->SizeX != Size.X || Target->SizeY != Size.Y)
	{
		Target->ResizeTarget(Size.X, Size.Y);
		LastPasses.Reset();
	}
}

bool FRuinPage::Bind(UObject* Game)
{
	check(IsInGameThread() && Game);
	if (Binding)
	{
		UE_LOG(LogRuinKit, Error, TEXT("Ruin: the page has an object already: open another page for %s"), *Game->GetName());
		return false;
	}
	Binding = MakeShared<FRuinBinding>(Game, Document);
	return true;
}

bool FRuinPage::Update(FIntPoint Size, float Scale, double Seconds)
{
	check(IsInGameThread());
	// What a press calls may let go of the page, or end the object.
	const TSharedRef<FRuinPage> Here = AsShared();
	if (Binding && Binding->Game.IsValid()) { Binding->Names.take_events(); }
	if (Binding && Binding->Game.IsValid()) { Binding->Names.flush(); }
	Size = Size.ComponentMax(FIntPoint(1, 1));
	bDrawn = false;
	// The streamer and a resize change the game's textures under the page.
	for (const TPair<FString, FGiven>& Pair : Given) { Describe(Pair.Key, Pair.Value.Texture.Get(), Pair.Value.Key); }
	if (!IsSet(ruin_document_set_time(Document, Seconds), TEXT("set the clock"))) { return false; }
	if (ruin_document_update(Document, Size.X, Size.Y, Scale) == RUIN_DAMAGE_ERROR)
	{
		return Worked(RUIN_ERROR_STATE, TEXT("lay out the page"));
	}
	if (!Core)
	{
		// The largest texture that Direct3D 12's and Vulkan's hardware all take.
		Core = ruin_core_new(FMath::Min<uint32>(8192, GetMax2DTextureDimension()));
		if (!Core) { return Worked(RUIN_ERROR_STATE, TEXT("make the render core")); }
		ruin_core_set_reads_blocks(Core, ReadsRuinBlocks());
		Renderer = MakeShared<FRuinRenderer, ESPMode::ThreadSafe>();
	}
	if (!Worked(ruin_core_update(Core, Document), TEXT("update the render core"))) { return false; }

	TSet<uint64> Keys;
	for (const TPair<FString, FGiven>& Pair : Given) { Keys.Add(Pair.Value.Key); }
	FRuinFrame Frame;
	TakeRuinFrame(Core, Keys, Frame);
	Frame.Size = Size;
	Frame.CanvasRenderer = Canvases;
	Uploaded = Frame.UploadBytes();
	AtlasLayers = Frame.AtlasLayers;
	PrepareTarget(Size);
	const bool bNew = Frame.BufferWrites.Num() > 0 || Frame.TexelWrites.Num() > 0 || Frame.PictureWrites.Num() > 0 || Frame.PictureDrops.Num() > 0;
	// What the game draws, into its textures or a canvas, may be another picture without the page knowing.
	if (!bNew && Keys.IsEmpty() && !Canvases && Frame.Passes == LastPasses) { return true; }
	LastPasses = Frame.Passes;
	bDrawn = true;

	// Read on the render thread, as a new texture has none here yet. A texture that goes waits for the commands before it.
	TArray<TTuple<uint64, const FTextureReference*, const FTextureResource*>> Textures;
	for (const TPair<FString, FGiven>& Pair : Given)
	{
		const UTexture* Texture = Pair.Value.Texture.Get();
		Textures.Emplace(Pair.Value.Key, &Texture->TextureReference, Texture->GetResource());
	}
	FTextureRenderTargetResource* Into = Target->GameThread_GetRenderTargetResource();
	ENQUEUE_RENDER_COMMAND(RuinKitDraw)(
		[Renderer = Renderer, Into, Frame = MoveTemp(Frame), Textures = MoveTemp(Textures)](FRHICommandListImmediate& RHICmdList) mutable
		{
			for (const auto& [Key, Reference, Texture] : Textures)
			{
				Frame.GameTextures.Add(Key, { Reference->TextureReferenceRHI, Texture ? Texture->TextureRHI : nullptr });
			}
			FRDGBuilder GraphBuilder(RHICmdList);
			Renderer->Upload(GraphBuilder, MoveTemp(Frame));
			FRDGTextureRef Drawn = RegisterExternalTexture(GraphBuilder, Into->GetRenderTargetTexture(), TEXT("RuinKit.Target"));
			Renderer->Draw(GraphBuilder, Drawn, {});
			GraphBuilder.SetTextureAccessFinal(Drawn, ERHIAccess::SRVMask);
			GraphBuilder.Execute();
		});
	return true;
}

uint64 FRuinPage::Node(const FString& Id) const
{
	const FUtf8 Named(Id);
	return ruin_document_element(Document, Named.Data(), Named.Len());
}

bool FRuinPage::SetText(const FString& Id, const FString& Text)
{
	const RuinNode At = Node(Id);
	const FUtf8 New(Text);
	return At != RUIN_NO_NODE && IsSet(ruin_document_set_text(Document, At, New.Data(), New.Len()), TEXT("change a text"));
}

bool FRuinPage::SetClass(const FString& Id, const FString& Class, bool bOn)
{
	const RuinNode At = Node(Id);
	const FUtf8 Named(Class);
	return At != RUIN_NO_NODE && IsSet(ruin_document_set_class(Document, At, Named.Data(), Named.Len(), bOn), TEXT("change a class"));
}

bool FRuinPage::AddLightning(const FString& Name)
{
	const FUtf8 Named(Name);
	return Worked(ruin_document_register_lightning(Document, Named.Data(), Named.Len()), TEXT("add the lightning"));
}

FString FRuinPage::GetValue(const FString& Id) const
{
	return Taken(ruin_document_value(Document, Node(Id)));
}

FString FRuinPage::GetDiagnostics() const
{
	return Taken(ruin_document_diagnostics(Document));
}

void FRuinPage::SetCanvasRenderer(TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> InRenderer)
{
	Canvases = MoveTemp(InRenderer);
	LastPasses.Reset();
}

void FRuinPage::SetImageTexture(const FString& Src, UTexture* Texture, TConstArrayView<FColor> Reference)
{
	check(IsInGameThread() && Texture);
	if (Texture->IsCurrentlyVirtualTextured() || Texture->GetMaterialType() != MCT_Texture2D)
	{
		UE_LOG(LogRuinKit, Warning, TEXT("Ruin can't draw %s as the picture %s: it takes 2D textures that aren't virtual"), *Texture->GetName(), *Src);
		return;
	}
	FGiven New;
	New.Texture.Reset(Texture);
	New.Key = ++LastKey;
	for (const FColor& C : Reference) { New.Reference.Append({ C.R, C.G, C.B, C.A }); }
	Given.Add(Src, MoveTemp(New));
	Describe(Src, Texture, LastKey);
}

void FRuinPage::Describe(const FString& Src, UTexture* Texture, uint64 Key)
{
	FGiven& Entry = Given.FindChecked(Src);
	const FIntPoint Size(int32(Texture->GetSurfaceWidth()), int32(Texture->GetSurfaceHeight()));
	int32 Levels = 1;
	// As the hardware gives its texels to a shader: decoded from sRGB, or never encoded.
	uint32 Flags = 0;
	if (UTexture2D* Still = Cast<UTexture2D>(Texture))
	{
		Levels = Still->GetNumMips();
		// The page reads one mip level, and the streamer can't tell which.
		Still->SetForceMipLevelsToBeResident(30.0f);
		const EPixelFormat Format = Still->GetPixelFormat();
		Flags = RUIN_TEXTURE_STRAIGHT | (Texture->SRGB || IsFloatFormat(Format) || Format == PF_BC6H ? RUIN_TEXTURE_LINEAR : 0)
			| (Still->HasAlphaChannel() ? 0 : RUIN_TEXTURE_OPAQUE);
	}
	else if (UTextureRenderTarget2D* Drawn = Cast<UTextureRenderTarget2D>(Texture))
	{
		Levels = Drawn->GetNumMips();
		// Most of what a game draws leaves something else than coverage in its alpha.
		Flags = RUIN_TEXTURE_OPAQUE | (Drawn->IsSRGB() || IsFloatFormat(Drawn->GetFormat()) ? RUIN_TEXTURE_LINEAR : 0);
	}
	if (Size.X <= 0 || Size.Y <= 0 || (Size == Entry.Size && Levels == Entry.Levels)) { return; }
	Entry.Size = Size;
	Entry.Levels = Levels;
	const FUtf8 Named(Src);
	IsSet(ruin_document_set_image_texture_as(Document, Named.Str(), Size.X, Size.Y, Key, FMath::Max(Levels, 1), Flags,
		Entry.Reference.IsEmpty() ? nullptr : Entry.Reference.GetData(), Entry.Reference.Num()), TEXT("give the page a texture"));
}

void FRuinPage::As(int32 Player) const
{
	ruin_document_set_input_user(Document, uint32(FMath::Clamp(Player, 1, 8)));
}

bool FRuinPage::Took(int32 Player, const RuinResponse& Response)
{
	const bool bTook = Response.taken || Response.outcome != RUIN_OUTCOME_IGNORED;
	if (Response.outcome == RUIN_OUTCOME_ACTIVATED || Response.outcome == RUIN_OUTCOME_SUBMITTED)
	{
		// Last: what the game does then can change the page.
		OnActivated.Broadcast(Player, Taken(ruin_document_attr(Document, Response.node, "id", RUIN_NUL)));
	}
	return bTook;
}

void FRuinPage::KeepPlayersApart()
{
	IsSet(ruin_document_set_player_input(Document, RUIN_PLAYER_INPUT_OWNER), TEXT("keep the players apart"));
}

bool FRuinPage::Focus(int32 Player, const FString& Id)
{
	const RuinNode At = Node(Id);
	return At != RUIN_NO_NODE && RUIN_CHANGE_FAILED != ruin_document_focus(Document, Player, At);
}

bool FRuinPage::HasFocus(int32 Player, const FString& Id) const
{
	const RuinNode At = Node(Id);
	return At != RUIN_NO_NODE && ruin_document_focused(Document, Player) == At;
}

bool FRuinPage::Key(int32 Player, const FKey& Key, const FString& Character, bool bDown, bool bRepeat, const FModifierKeysState& Mods)
{
	As(Player);
	if (Key.IsGamepadKey())
	{
		const int32 Button = RuinPadButton(Key);
		// Ruin repeats a held direction itself.
		return Button != INDEX_NONE && (bRepeat || Took(Player, ruin_document_pad_button(Document, Button, bDown ? RUIN_PRESS_DOWN : RUIN_PRESS_UP)));
	}
	const FRuinKeyNames Names = RuinKeyNames(Key, Character, Mods.IsShiftDown());
	const FUtf8 Means(Names.Key), Code(Names.Code);
	const uint32 Bits = (Mods.IsShiftDown() ? RUIN_MOD_SHIFT : 0) | (Mods.IsControlDown() ? RUIN_MOD_CTRL : 0)
		| (Mods.IsAltDown() ? RUIN_MOD_ALT : 0) | (Mods.IsCommandDown() ? RUIN_MOD_META : 0);
	return Took(Player, ruin_document_key(Document, Means.Data(), Means.Len(), Code.Data(), Code.Len(), !bDown ? RUIN_PRESS_UP : bRepeat ? RUIN_PRESS_HELD : RUIN_PRESS_DOWN, Bits));
}

bool FRuinPage::Axis(int32 Player, const FKey& Key, float Value)
{
	// Unreal's sticks go up, Ruin's go down as pages do.
	const int32 Index = Key == EKeys::Gamepad_LeftX ? 0 : Key == EKeys::Gamepad_LeftY ? 1 : Key == EKeys::Gamepad_RightX ? 2 : Key == EKeys::Gamepad_RightY ? 3 : INDEX_NONE;
	if (Index == INDEX_NONE) { return false; }
	As(Player);
	return Took(Player, ruin_document_pad_axis(Document, Index, Index % 2 == 1 ? -Value : Value));
}

bool FRuinPage::Text(int32 Player, const FString& Text)
{
	As(Player);
	const FUtf8 Typed(Text);
	return Took(Player, ruin_document_text(Document, Typed.Data(), Typed.Len()));
}

bool FRuinPage::Compose(int32 Player, const FString& Text)
{
	As(Player);
	const FUtf8 Typed(Text);
	return Took(Player, ruin_document_compose(Document, Typed.Data(), Typed.Len(), RUIN_NUL, RUIN_NUL));
}

bool FRuinPage::PointerMove(int32 Player, FVector2f At)
{
	As(Player);
	return Took(Player, ruin_document_pointer_move(Document, At.X, At.Y));
}

bool FRuinPage::PointerButton(int32 Player, FVector2f At, int32 Button, bool bDown)
{
	static const uint32 Buttons[] = { RUIN_BUTTON_PRIMARY, RUIN_BUTTON_SECONDARY, RUIN_BUTTON_MIDDLE, RUIN_BUTTON_BACK, RUIN_BUTTON_FORWARD };
	if (Button < 0 || Button >= UE_ARRAY_COUNT(Buttons)) { return false; }
	As(Player);
	return Took(Player, bDown ? ruin_document_pointer_down(Document, At.X, At.Y, Buttons[Button]) : ruin_document_pointer_up(Document, At.X, At.Y, Buttons[Button]));
}

void FRuinPage::PointerLeave(int32 Player)
{
	As(Player);
	ruin_document_pointer_leave(Document);
}

bool FRuinPage::Wheel(int32 Player, FVector2f Notches)
{
	As(Player);
	return Took(Player, ruin_document_wheel_lines(Document, Notches.X, Notches.Y));
}

void FRuinPage::LetGo(int32 Player)
{
	As(Player);
	ruin_document_blur(Document);
}

void FRuinPage::SetGamepad(int32 Player, bool bHas, const FString& Name)
{
	const FUtf8 Named(Name);
	IsSet(ruin_document_set_pad(Document, Player, bHas ? ruin_pad_identify(0, 0, Named.Data(), Named.Len()) : RUIN_PAD_NONE), TEXT("say which gamepad a player has"));
}

bool FRuinPage::IsTyping(int32 Player, FString& OutValue)
{
	As(Player);
	RuinTextInput Field = {};
	if (!ruin_document_text_input(Document, &Field)) { return false; }
	OutValue = Taken(ruin_document_value(Document, Field.field));
	return true;
}

bool FRuinPage::CommitField(int32 Player, const FString& Value, bool bSubmit)
{
	As(Player);
	const FUtf8 New(Value);
	return Took(Player, ruin_document_commit_text(Document, New.Data(), New.Len(), bSubmit ? RUIN_SUBMIT_YES : RUIN_SUBMIT_NO));
}

TArray<FColor> FRuinPage::ReadPixels() const
{
	TArray<FColor> Pixels;
	if (!Target) { return Pixels; }
	FTextureRenderTargetResource* From = Target->GameThread_GetRenderTargetResource();
	FReadSurfaceDataFlags Flags(RCM_UNorm, CubeFace_MAX);
	Flags.SetLinearToGamma(false);
	From->ReadPixels(Pixels, Flags, FIntRect(0, 0, Target->SizeX, Target->SizeY));
	return Pixels;
}

TArray<FColor> FRuinPage::DrawOnCpu(FIntPoint& OutSize) const
{
	TArray<FColor> Pixels;
	RuinImage Image = {};
	if (!Worked(ruin_document_render_cpu(Document, &Image), TEXT("draw on the CPU"))) { return Pixels; }
	OutSize = FIntPoint(Image.width, Image.height);
	Pixels.SetNumUninitialized(int32(Image.len / 4));
	for (int32 I = 0; I < Pixels.Num(); ++I)
	{
		// Its alpha isn't multiplied in, and the texture's is.
		const uint8* P = Image.pixels + I * 4;
		const auto Times = [Alpha = uint32(P[3])](uint8 V) { return uint8((V * Alpha + 127) / 255); };
		Pixels[I] = FColor(Times(P[0]), Times(P[1]), Times(P[2]), P[3]);
	}
	ruin_image_free(&Image);
	return Pixels;
}
