// What a studio runs on its own platform: the menu as two players use it, and a page of what's hardest to draw. Each frame
// that Unreal's GPU drew is compared with the same one from Ruin's CPU renderer.

#include "RuinMenu.h"

#include "Engine/Texture2D.h"
#include "InputCoreTypes.h"
#include "GenericPlatform/GenericApplication.h"
#include "ImageUtils.h"
#include "Misc/FileHelper.h"
#include "RenderingThread.h"
#include "TextureResource.h"
#include "UObject/StrongObjectPtr.h"

#include "RuinPage.h"
#include "RuinShop.h"

namespace
{
	struct FChecks
	{
		FString Report;
		int32 Failed = 0;
		/** Where the pictures of a frame that's drawn wrong go, or empty. */
		FString Pictures;

		bool Check(bool bHeld, const FString& What)
		{
			Report += FString::Printf(TEXT("%s: %s\n"), bHeld ? TEXT("ok") : TEXT("FAILED"), *What);
			Failed += bHeld ? 0 : 1;
			return bHeld;
		}

		void Save(const TCHAR* By, FIntPoint Size, TConstArrayView<FColor> Pixels) const
		{
			TArray64<uint8> Png;
			FImageUtils::PNGCompressImageArray(Size.X, Size.Y, TArrayView64<const FColor>(Pixels.GetData(), Pixels.Num()), Png);
			FFileHelper::SaveArrayToFile(Png, *FString::Printf(TEXT("%s.%d.%s.png"), *Pictures, Failed, By));
		}

		/** Updates the page, and compares what the GPU drew: at most 0.1% of the pixels may be more than 3 off, as in Ruin's own tests. */
		void Frame(FRuinPage& Page, const TCHAR* What, FIntPoint Size, float Scale, double Time)
		{
			if (!Check(Page.Update(Size, Scale, Time), FString::Printf(TEXT("%s: the page is laid out"), What))) { return; }
			const TArray<FColor> Gpu = Page.ReadPixels();
			FIntPoint CpuSize = FIntPoint::ZeroValue;
			const TArray<FColor> Cpu = Page.DrawOnCpu(CpuSize);
			if (!Check(CpuSize == Size && Gpu.Num() == Cpu.Num() && Gpu.Num() > 0, FString::Printf(TEXT("%s: both drew it"), What))) { return; }
			int32 Off = 0, Worst = 0;
			for (int32 I = 0; I < Gpu.Num(); ++I)
			{
				const auto Apart = [](uint8 A, uint8 B) { return FMath::Abs(int32(A) - int32(B)); };
				const int32 By = FMath::Max(FMath::Max(Apart(Gpu[I].R, Cpu[I].R), Apart(Gpu[I].G, Cpu[I].G)), FMath::Max(Apart(Gpu[I].B, Cpu[I].B), Apart(Gpu[I].A, Cpu[I].A)));
				Worst = FMath::Max(Worst, By);
				Off += By > 3 ? 1 : 0;
			}
			const bool bSame = Check(Off <= Gpu.Num() / 1000, FString::Printf(TEXT("%s: drawn as Ruin's CPU renderer does (%d of %d pixels off, at most by %d; %llu bytes uploaded)"),
				What, Off, Gpu.Num(), Worst, Page.GetUploaded()));
			if (!bSame && !Pictures.IsEmpty())
			{
				Save(TEXT("gpu"), Size, Gpu);
				Save(TEXT("cpu"), Size, Cpu);
			}
		}
	};

	/** A press and release of a gamepad's button. */
	bool Press(FRuinPage& Page, int32 Player, const FKey& Button)
	{
		const bool bDown = Page.Key(Player, Button, FString(), FRuinPage::EPress::Down, FModifierKeysState());
		const bool bUp = Page.Key(Player, Button, FString(), FRuinPage::EPress::Up, FModifierKeysState());
		return bDown || bUp;
	}

	void CheckMenu(FChecks& T)
	{
		const TSharedPtr<FRuinPage> Menu = URuinMenu::Open();
		if (!T.Check(Menu.IsValid(), TEXT("the menu opens from memory"))) { return; }
		T.Check(Menu->GetDiagnostics().IsEmpty(), TEXT("the page has no problems"));
		const TSharedPtr<FRuinPage> Cooked = URuinMenu::Open(Menu->Cook());
		T.Check(!Menu->WasCooked() && Cooked.IsValid() && Cooked->WasCooked(), TEXT("it opens from what it was cooked to"));
		TArray<TPair<int32, FString>> Pressed;
		Menu->OnActivated.AddLambda([&Pressed](int32 Player, const FString& Id) { Pressed.Emplace(Player, Id); });
		FIntPoint Size(424, 272);
		T.Frame(*Menu, TEXT("the first frame"), Size, 1, 0);

		T.Check(Menu->Focus(1, TEXT("play")) && Menu->Focus(2, TEXT("name")), TEXT("each player has a place to start"));
		Press(*Menu, 1, EKeys::Gamepad_DPad_Down);
		T.Check(Menu->HasFocus(1, TEXT("options")) && Menu->HasFocus(2, TEXT("name")), TEXT("the d-pad moves its own player"));
		T.Frame(*Menu, TEXT("player 1 moves down"), Size, 1, 0);
		Press(*Menu, 1, EKeys::Gamepad_FaceButton_Bottom);
		T.Check(Pressed.Num() == 1 && Pressed[0].Key == 1 && Pressed[0].Value == TEXT("options"), TEXT("player 1 picks Options"));
		T.Check(Menu->SetText(TEXT("said"), TEXT("Options it is")), TEXT("the game changes a text"));
		T.Frame(*Menu, TEXT("the text changes"), Size, 1, 0);

		FString Typing;
		T.Check(Menu->IsTyping(2, Typing) && Typing.IsEmpty(), TEXT("player 2 is in an empty field"));
		Menu->Compose(2, TEXT("Mi"));
		T.Frame(*Menu, TEXT("a word being composed"), Size, 1, 0);
		T.Check(Menu->Text(2, TEXT("Mira")) && Menu->GetValue(TEXT("name")) == TEXT("Mira"), TEXT("player 2 types a name"));
		T.Check(Menu->CommitField(2, TEXT("Mirabel"), FRuinPage::ESubmit::No) && Menu->GetValue(TEXT("name")) == TEXT("Mirabel"), TEXT("a console's keyboard fills the field"));
		T.Frame(*Menu, TEXT("the name is typed"), Size, 1, 0);

		Menu->Focus(2, TEXT("ready"));
		Menu->GamepadConnected(2, TEXT("DualSense"));
		Menu->Key(2, EKeys::Gamepad_FaceButton_Bottom, FString(), FRuinPage::EPress::Down, FModifierKeysState());
		Menu->LetGo(2);
		Menu->GamepadDisconnected(2);
		T.Check(Pressed.Num() == 1, TEXT("a gamepad that goes with a button held presses nothing"));
		Press(*Menu, 1, EKeys::Gamepad_DPad_Up);
		T.Check(Menu->HasFocus(1, TEXT("play")), TEXT("player 1 plays on"));
		Menu->GamepadConnected(2, TEXT("DualSense"));
		T.Check(Menu->HasFocus(2, TEXT("ready")) || Menu->Focus(2, TEXT("ready")), TEXT("player 2 is back where they were"));
		Press(*Menu, 2, EKeys::Gamepad_FaceButton_Bottom);
		T.Check(Pressed.Num() == 2 && Pressed[1].Key == 2 && Pressed[1].Value == TEXT("ready"), TEXT("player 2 is ready"));
		T.Frame(*Menu, TEXT("the gamepad comes back"), Size, 1, 0);

		const TArray<FColor> Before = Menu->ReadPixels();
		T.Check(Menu->Update(Size, 1, 0) && Menu->GetUploaded() == 0 && !Menu->HasDrawn(), TEXT("a paused frame uploads and draws nothing"));
		T.Check(Menu->ReadPixels() == Before, TEXT("and stays as it was"));
		T.Frame(*Menu, TEXT("the game goes on"), Size, 1, 0.75);
		T.Check(Menu->ReadPixels() != Before, TEXT("the animation moves"));
		Size *= 2;
		T.Frame(*Menu, TEXT("twice the size"), Size, 2, 0.75);

		const TArray<FColor> Last = Menu->ReadPixels();
		Menu->ForgetGpu();
		T.Frame(*Menu, TEXT("the GPU's memory is lost"), Size, 2, 0.75);
		T.Check(Menu->ReadPixels() == Last, TEXT("the page is drawn whole as it was drawn piece by piece"));
		T.Check(Menu->GetValue(TEXT("name")) == TEXT("Mirabel") && Menu->HasFocus(1, TEXT("play")), TEXT("and nothing in it was lost"));
	}

	/** A page whose values and handlers are an object's of the game's, found by their names. */
	void CheckBinding(FChecks& T)
	{
		const TStrongObjectPtr<URuinShop> Shop(NewObject<URuinShop>());
		Shop->Items = { { TEXT("Lamp"), 12 }, { TEXT("Rope"), 5 } };
		TSharedPtr<FRuinPage> Page = FRuinPage::FromMemory(TEXT(R"html(<!doctype html><body>
<ul>{{for item, row in items}}<li>{{item.name}} {{item.price}} <button on:activated="{{buy(row)}}">Buy</button></li>{{/for}}</ul>
<input id="gold" value="{{gold}}"></body>)html"), {});
		if (!T.Check(Page.IsValid() && Page->Bind(Shop.Get()), TEXT("a page is bound to an object"))) { return; }
		const FIntPoint Size(320, 200);
		T.Frame(*Page, TEXT("the shop"), Size, 1, 0);
		T.Check(Page->GetValue(TEXT("gold")) == TEXT("25"), TEXT("it shows the object's value"));
		T.Check(Page->Update(Size, 1, 0) && Page->GetUploaded() == 0 && !Page->HasDrawn(), TEXT("with nothing changed, it uploads and draws nothing"));

		Press(*Page, 1, EKeys::Tab);
		Press(*Page, 1, EKeys::Gamepad_FaceButton_Bottom);
		T.Check(Shop->Items.Num() == 2, TEXT("a press waits for the update"));
		T.Frame(*Page, TEXT("the lamp is bought"), Size, 1, 0);
		T.Check(Shop->Items.Num() == 1 && Shop->Items[0].Name == TEXT("Rope") && Shop->Gold == 13, TEXT("a press calls the object's function"));
		T.Check(Page->GetValue(TEXT("gold")) == TEXT("13"), TEXT("what it changed shows in the same frame"));

		Page->Focus(1, TEXT("gold"));
		Page->CommitField(1, TEXT("40"), FRuinPage::ESubmit::No);
		T.Frame(*Page, TEXT("the gold is typed"), Size, 1, 0);
		T.Check(Shop->Gold == 40, TEXT("what's typed is set on the object"));

		Shop->MarkAsGarbage();
		T.Frame(*Page, TEXT("the object is gone"), Size, 1, 0);
		T.Check(Page->GetValue(TEXT("gold")) == TEXT("40"), TEXT("the page keeps what it showed"));
	}

	/** Clips that curve, layers, filters, backdrops, an effect, a texture of the game's, and an atlas that has to grow. */
	void CheckDrawing(FChecks& T)
	{
		FString Shapes;
		for (int32 K = 0; K < 12; ++K)
		{
			FString Points;
			for (int32 I = 0; I < 24; ++I)
			{
				const double A = I * UE_TWO_PI / 24, R = I % 2 == 0 ? 290 : 250 - 4 * K;
				Points += FString::Printf(TEXT("%s%d %d"), I == 0 ? TEXT("M") : TEXT("L"), FMath::RoundToInt32(295 + R * FMath::Cos(A)), FMath::RoundToInt32(295 + R * FMath::Sin(A)));
			}
			const TCHAR* const Colors[] = { TEXT("#c33"), TEXT("#36c"), TEXT("#3a6"), TEXT("#b80") };
			Shapes += FString::Printf(TEXT("<div class='more'><svg width='800' height='600' viewBox='%d 0 800 600'><clipPath id='c%d'><path d='%sZ'/></clipPath>")
				TEXT("<rect width='590' height='590' fill='%s' clip-path='url(#c%d)'/></svg></div>"), -17 * K, K, *Points, Colors[K % 4], K);
		}
		const FString Html = TEXT("<!doctype html><html><head><style>")
			// Opaque: an effect adds light, and over nothing the CPU's image, whose alpha isn't multiplied in, can't say how much.
			TEXT("html { background: #f4f0e8 }")
			TEXT("body { margin: 0; background: linear-gradient(#f4f0e8, #c8d4e8); font: 15px sans-serif; color: #223 }")
			TEXT(".at { position: absolute } .more { display: none } .on .more { display: block } svg { position: absolute; left: 0; top: 0 }")
			TEXT("</style></head><body><p style='margin: 10px'>Words, a <b>bold</b> one and an <i>accent</i>: café</p>")
			TEXT("<div class='at' style='left: 20px; top: 50px; width: 120px; height: 80px; border-radius: 40px; overflow: hidden; background: #246'>")
			TEXT("<div style='width: 200px; height: 30px; margin: 25px 0; background: #fb4; transform: rotate(-12deg)'></div></div>")
			TEXT("<div class='at' id='pair' style='left: 160px; top: 50px; opacity: .5'><div style='width: 60px; height: 60px; background: #c33'></div>")
			TEXT("<div style='width: 60px; height: 60px; margin: -30px 0 0 30px; background: #36c'></div></div>")
			TEXT("<div class='at' style='left: 280px; top: 50px; width: 80px; height: 80px; background: #3a6; filter: blur(4px)'></div>")
			TEXT("<img class='at' src='portrait' alt='' style='left: 400px; top: 50px; width: 96px; height: 64px; border-radius: 12px'>")
			TEXT("<div class='at' style='left: 90px; top: 90px; width: 260px; height: 90px; backdrop-filter: blur(6px); background: #fff4; border: 1px solid #fff8'></div>")
			TEXT("<div class='at' style='left: 520px; top: 60px; width: 160px; height: 60px; background: #223; effect: lightning'></div>")
			TEXT("<div id='all'>") + Shapes + TEXT("</div></body></html>");
		const TSharedPtr<FRuinPage> Page = FRuinPage::FromMemory(Html, nullptr);
		if (!T.Check(Page.IsValid(), TEXT("the page of shapes opens"))) { return; }
		T.Check(Page->AddLightning(), TEXT("it has an effect"));

		const FIntPoint Picture(48, 32);
		TArray<FColor> Pixels;
		for (int32 I = 0; I < Picture.X * Picture.Y; ++I)
		{
			Pixels.Add(FColor(uint8(I % Picture.X * 5), uint8(I / Picture.X * 7), (I / 8 + I / Picture.X / 8) % 2 == 0 ? 220 : 40, 255));
		}
		UTexture2D* Texture = UTexture2D::CreateTransient(Picture.X, Picture.Y, PF_B8G8R8A8);
		if (T.Check(Texture != nullptr, TEXT("the game has a texture")))
		{
			// Encoded as it is, so that no conversion to linear light rounds it before the comparison.
			Texture->SRGB = false;
			FByteBulkData& Bulk = Texture->GetPlatformData()->Mips[0].BulkData;
			FMemory::Memcpy(Bulk.Lock(LOCK_READ_WRITE), Pixels.GetData(), Pixels.Num() * sizeof(FColor));
			Bulk.Unlock();
			Texture->UpdateResource();
			FlushRenderingCommands();
			Page->SetImageTexture(TEXT("portrait"), Texture, Pixels);
		}

		const FIntPoint Size(800, 600);
		T.Frame(*Page, TEXT("clips, layers, filters, an effect and a texture"), Size, 1, 0.1);
		T.Frame(*Page, TEXT("the effect moves"), Size, 1, 0.2);
		const uint32 Layers = Page->GetAtlasLayers();
		Page->SetClass(TEXT("all"), TEXT("on"), true);
		T.Frame(*Page, TEXT("more shapes than the atlas had room for"), Size, 1, 0.2);
		T.Check(Page->GetAtlasLayers() > Layers, TEXT("the atlas grew"));
		Page->SetClass(TEXT("all"), TEXT("on"), false);
		T.Frame(*Page, TEXT("and the page without them again"), Size, 1, 0.2);
		const TArray<FColor> Patched = Page->ReadPixels();
		Page->ForgetGpu();
		T.Frame(*Page, TEXT("the same, drawn whole"), Size, 1, 0.2);
		T.Check(Page->ReadPixels() == Patched, TEXT("whole and piece by piece are the same"));
	}
}

FString RunRuinKitSelftest(const FString& Pictures, bool& bOutPassed)
{
	FChecks T;
	T.Pictures = Pictures;
	CheckMenu(T);
	CheckBinding(T);
	CheckDrawing(T);
	bOutPassed = T.Failed == 0;
	T.Report += FString::Printf(TEXT("RUIN SELFTEST: %s\n"), bOutPassed ? TEXT("PASS") : TEXT("FAIL"));
	return T.Report;
}
