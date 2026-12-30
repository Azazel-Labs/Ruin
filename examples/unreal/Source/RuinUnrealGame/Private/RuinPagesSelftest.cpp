#include "RuinPagesSelftest.h"

#include "Engine/GameViewportClient.h"
#include "Engine/World.h"
#include "Framework/Application/SlateApplication.h"
#include "HAL/FileManager.h"
#include "Misc/App.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "UObject/StrongObjectPtr.h"
#include "Widgets/Input/SButton.h"

#include "Ferreal/RuinView.h"

namespace
{
/** A page with one button, and how often it was pressed. */
struct FRuinShownPage
{
	FRuinShownPage(UGameViewportClient* Viewport, const TCHAR* Name, const FString& Html, ERuinTakes Takes, int32 ZOrder)
		: View(NewObject<URuinView>())
	{
		const FString File = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / Name);
		FFileHelper::SaveStringToFile(Html, *File);
		View->OpenPage(File);
		IFileManager::Get().Delete(*File);
		View->SetHandler(TEXT("press"), FRuinHandler::CreateLambda([this](const TArray<TSharedPtr<FJsonValue>>&) { ++Presses; }));
		View->SetTakes(Takes);
		View->AddToViewport(Viewport, ZOrder);
	}
	~FRuinShownPage() { View->RemoveFromViewport(); }

	TStrongObjectPtr<URuinView> View;
	int32 Presses = 0;
};

struct FRuinPagesCheck
{
	explicit FRuinPagesCheck(UGameViewportClient* InViewport) : Viewport(InViewport)
	{
		Behind = SNew(SButton).ClickMethod(EButtonClickMethod::MouseDown).OnClicked_Lambda([this] { ++Clicks; return FReply::Handled(); });
		// Over the demo's own page.
		Viewport->AddViewportWidgetContent(Behind.ToSharedRef(), 11);
		Map = MakeUnique<FRuinShownPage>(Viewport, TEXT("RuinMap.html"), Page(20, TEXT("m pad:select")), ERuinTakes::Shown, 12);
		Bag = MakeUnique<FRuinShownPage>(Viewport, TEXT("RuinBag.html"), Page(220, TEXT("i")), ERuinTakes::Shown, 13);
	}
	~FRuinPagesCheck() { Viewport->RemoveViewportWidgetContent(Behind.ToSharedRef()); }

	static FString Page(int32 Left, const TCHAR* Key)
	{
		return FString::Printf(TEXT("<style>button { position: absolute; left: %dpx; top: 20px; width: 100px; height: 40px }</style>")
			TEXT("<button accesskey=\"%s\" data-on-activated=\"press()\">Go</button>"), Left, Key);
	}

	void Need(bool bGood, const TCHAR* What)
	{
		if (!bGood) { Wrong += FString::Printf(TEXT("pages: %s; "), What); }
	}

	/** The mouse, in the pages' own units. */
	void Click(double X, double Y)
	{
		FSlateApplication& Slate = FSlateApplication::Get();
		const FVector2D At = Map->View->TakeWidget()->GetTickSpaceGeometry().LocalToAbsolute(FVector2D(X, Y));
		const auto Event = [&](const FKey& Button, bool bHeld)
		{
			TSet<FKey> Held;
			if (bHeld) { Held.Add(EKeys::LeftMouseButton); }
			return FPointerEvent(Slate.GetUserIndexForMouse(), FSlateApplicationBase::CursorPointerIndex, At, At, Held, Button, 0.0f, FModifierKeysState());
		};
		Slate.ProcessMouseMoveEvent(Event(EKeys::Invalid, false));
		Slate.ProcessMouseButtonDownEvent(nullptr, Event(EKeys::LeftMouseButton, true));
		Slate.ProcessMouseButtonUpEvent(Event(EKeys::LeftMouseButton, false));
	}

	/** A key, as the game gets it: no page has the focus. */
	void Press(const FKey& Key)
	{
		FSlateApplication& Slate = FSlateApplication::Get();
		Slate.SetAllUserFocusToGameViewport();
		Slate.ProcessKeyDownEvent(FKeyEvent(Key, FModifierKeysState(), 0, false, 0, 0));
		Slate.ProcessKeyUpEvent(FKeyEvent(Key, FModifierKeysState(), 0, false, 0, 0));
	}

	/** What was pressed since the last time: the map, the bag, the window, what only watches and what's behind them all. */
	FString Pressed()
	{
		FString All;
		const auto Say = [&](const TCHAR* Name, int32& Count)
		{
			for (; Count > 0; --Count) { All += Name; }
		};
		Say(TEXT("map "), Map->Presses);
		Say(TEXT("bag "), Bag->Presses);
		if (Over) { Say(TEXT("over "), Over->Presses); }
		Say(TEXT("behind "), Clicks);
		return All.TrimEnd();
	}

	void Expect(const TCHAR* What, const TCHAR* Now)
	{
		const FString Found = Pressed();
		if (Found != What) { Wrong += FString::Printf(TEXT("pages: %s pressed \"%s\", not \"%s\"; "), Now, *Found, What); }
	}

	void Step(int32 Which)
	{
		switch (Which)
		{
		case 0: Click(50, 40); break;
		case 1: Expect(TEXT("map"), TEXT("a click on the page that's under another")); Click(250, 40); break;
		case 2: Expect(TEXT("bag"), TEXT("a click on the page in front")); Click(150, 200); break;
		case 3: Expect(TEXT("behind"), TEXT("a click where no page shows anything")); Press(EKeys::M); Press(EKeys::I); break;
		case 4: Expect(TEXT("map bag"), TEXT("M and I")); Press(EKeys::Gamepad_Special_Left); Press(EKeys::X); break;
		case 5:
			Expect(TEXT("map"), TEXT("a gamepad's button, and a key that's no page's"));
			Over = MakeUnique<FRuinShownPage>(Viewport, TEXT("RuinOver.html"), Page(420, TEXT("o")), ERuinTakes::Everywhere, 20);
			break;
		case 6: Click(50, 40); Click(150, 200); Press(EKeys::M); break;
		case 7: Expect(TEXT(""), TEXT("a click and a key beside a window's button")); Click(450, 40); Press(EKeys::O); break;
		case 8:
			Expect(TEXT("over over"), TEXT("a window's own button"));
			Over->View->SetTakes(ERuinTakes::Nothing);
			break;
		case 9: Click(50, 40); Click(450, 40); Press(EKeys::I); break;
		case 10: Expect(TEXT("map bag over behind"), TEXT("what's under a page that only watches")); break;
		default: break;
		}
	}

	UGameViewportClient* Viewport;
	TSharedPtr<SButton> Behind;
	TUniquePtr<FRuinShownPage> Map, Bag, Over;
	int32 Clicks = 0;
	int32 Frame = 0;
	FString Wrong;
};

#if RUIN_INSPECTOR
/** The inspector over a page whose file is saved twice: it looks just as it did, with what was picked and the row that was folded. */
struct FRuinReloadCheck
{
	explicit FRuinReloadCheck(UGameViewportClient* Viewport)
		: File(FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / TEXT("RuinReload.html"))), View(NewObject<URuinView>())
	{
		Save(TEXT("red"));
		View->OpenPage(File);
		View->OnReloaded.AddLambda([this] { ++Reloads; });
		View->AddToViewport(Viewport, 30);
	}
	~FRuinReloadCheck()
	{
		View->OnReloaded.Clear();
		View->RemoveFromViewport();
		IFileManager::Get().Delete(*File);
	}

	void Save(const TCHAR* Color)
	{
		Saved = FPlatformTime::Seconds();
		FFileHelper::SaveStringToFile(FString::Printf(TEXT("<style>body { margin: 0 } button { width: 100px; height: 40px }</style>")
			TEXT("<div id=\"menu\"><button id=\"play\">Play</button></div><p style=\"color: %s\">A line</p>"), Color), *File);
	}

	void Press(const FKey& Key, int32 Mods = 0)
	{
		View->KeyOrPadInput(Key, FString(), ERuinPress::Down, Mods);
		View->KeyOrPadInput(Key, FString(), ERuinPress::Up, 0);
	}

	void Need(bool bGood, const TCHAR* What)
	{
		if (!bGood) { Wrong += FString::Printf(TEXT("a reload with the inspector: %s; "), What); }
	}

	/** Whether it's done. */
	bool Step()
	{
		const int32 Inspector = 1;
		switch (++At)
		{
		case 1: Press(EKeys::W, 3); break;
		case 2:
			Seen = View->ReadPixels(Inspector);
			Need(!Seen.IsEmpty(), TEXT("it doesn't open"));
			// It opens picking.
			View->PointerInput(1, 10.0f, 10.0f, 0);
			View->PointerInput(2, 10.0f, 10.0f, 0);
			break;
		case 3:
		{
			const TArray<uint8> Now = View->ReadPixels(Inspector);
			Need(Now != Seen, TEXT("nothing is picked"));
			Seen = Now;
			// To the row that this one is in, and that one folded.
			Press(EKeys::Left);
			Press(EKeys::Left);
			break;
		}
		case 4:
		case 5:
		{
			const TArray<uint8> Now = View->ReadPixels(Inspector), Page = View->ReadPixels(0);
			Need(At == 4 ? Now != Seen : Now == Seen, At == 4 ? TEXT("no row is folded") : TEXT("it looks different after the first"));
			Need(At == 4 || Page != SeenPage, TEXT("the page is as it was"));
			Seen = Now;
			SeenPage = Page;
			Save(At == 4 ? TEXT("blue") : TEXT("green"));
			break;
		}
		case 6:
			Need(View->ReadPixels(Inspector) == Seen, TEXT("it looks different after the second"));
			Press(EKeys::Escape);
			break;
		default:
			Need(View->GetTarget(Inspector) == nullptr, TEXT("it doesn't close"));
			return true;
		}
		return false;
	}

	/** Each frame. */
	bool Tick()
	{
		const double Since = FPlatformTime::Seconds() - Saved;
		// The page looks at its files twice a second.
		if (Reloads < At - 3 && At <= 5)
		{
			Frame = 0;
			if (Since < 10.0) { return false; }
			Need(false, TEXT("the page isn't opened again"));
			return true;
		}
		// Unreal has the time of a file in whole seconds: two saves in one look like one.
		if ((At == 3 || At == 4) && Since < 1.1) { return false; }
		return ++Frame % 4 == 0 && Step();
	}

	FString File;
	TStrongObjectPtr<URuinView> View;
	TArray<uint8> Seen, SeenPage;
	int32 At = 0;
	int32 Frame = 0;
	int32 Reloads = 0;
	double Saved = 0.0;
	FString Wrong;
};
#endif
}

bool CheckRuinPages(UWorld* World, FString& Wrong)
{
	// Without a graphics device, Slate lays nothing out: there's nothing to click.
	if (!FApp::CanEverRender()) { return true; }
	static TUniquePtr<FRuinPagesCheck> Check;
	if (!Check) { Check = MakeUnique<FRuinPagesCheck>(World->GetGameViewport()); }
	// Each step's pages are drawn, and what was pressed is told, before the next.
	const int32 Each = 3, Steps = 11;
	const int32 Frame = ++Check->Frame;
	if (Frame % Each == 0) { Check->Step(Frame / Each - 1); }
	if (Frame < Each * Steps) { return false; }
	Wrong = Check->Wrong;
	Check.Reset();
	return true;
}

bool CheckRuinReload(UWorld* World, FString& Wrong)
{
#if RUIN_INSPECTOR
	if (!FApp::CanEverRender()) { return true; }
	static TUniquePtr<FRuinReloadCheck> Check;
	if (!Check) { Check = MakeUnique<FRuinReloadCheck>(World->GetGameViewport()); }
	if (!Check->Tick()) { return false; }
	Wrong = Check->Wrong;
	Check.Reset();
#endif
	return true;
}
