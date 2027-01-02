#include "RuinMenu.h"

#include "Engine/GameViewportClient.h"
#include "Engine/World.h"
#include "Framework/Application/SlateApplication.h"
#include "GameFramework/PlayerController.h"
#include "HAL/PlatformMisc.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "UnrealClient.h"

#include "RuinPage.h"
#include "SRuinPage.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinMenu, Log, All);

/** Frames drawn before the picture or the selftest, for the window and the shaders to settle. */
static constexpr int32 SettledAfter = 30;

static const TCHAR* const Markup = TEXT(R"(<!doctype html>
<html><head><link rel="stylesheet" href="menu.css"></head><body>
<h1>Lantern Bay</h1>
<section id="one" player="1"><h2>Player 1</h2>
<button id="play">Play</button><button id="options">Options</button><p id="said">Pick one</p></section>
<section id="two" player="2"><h2>Player 2</h2>
<input id="name"><button id="ready">Ready</button><p id="state">Not ready</p></section>
<div id="glow"></div>
</body></html>)");

static const TCHAR* const Style = TEXT(R"(
body { margin: 0; color: #e8ecf4; font: 16px sans-serif; }
h1 { margin: 0; padding: 16px 20px; font-size: 26px; }
section { position: absolute; top: 72px; width: 180px; height: 150px; padding: 10px; overflow: hidden;
          background: #202a3c; border-radius: 10px; opacity: 0.95; }
#one { left: 16px; } #two { left: 224px; }
h2 { margin: 0 0 8px; font-size: 15px; color: #9fb4d8; }
button, input { display: block; width: 150px; height: 28px; margin: 0 0 8px; border: 2px solid #3a4c6c;
                border-radius: 6px; background: #2a374f; color: #ffffff; font: 15px sans-serif; }
button:focus, input:focus { border-color: #ffb454; background: #3b4a66; outline: none; }
p { margin: 0; }
#glow { position: absolute; left: 16px; top: 254px; height: 6px; width: 40px; background: #ffb454;
        animation: glow 2s linear infinite alternate; }
@keyframes glow { from { opacity: 0.2; } to { opacity: 1; } }
)");

TSharedPtr<FRuinPage> URuinMenu::Open(TConstArrayView<uint8> Cooked)
{
	const TSharedPtr<FRuinPage> Menu = FRuinPage::FromMemory(Markup, [](const FString& Name, TArray<uint8>& Bytes)
	{
		if (Name != TEXT("menu.css")) { return false; }
		const FTCHARToUTF8 Text(Style);
		Bytes.Append(reinterpret_cast<const uint8*>(Text.Get()), Text.Length());
		return true;
	}, Cooked);
	if (Menu) { Menu->KeepPlayersApart(); }
	return Menu;
}

bool URuinMenu::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game || WorldType == EWorldType::PIE;
}

void URuinMenu::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	bSelftest = FParse::Param(FCommandLine::Get(), TEXT("RuinSelftest"));
	FParse::Value(FCommandLine::Get(), TEXT("RuinShot="), Shot);
	Page = Open();
	UGameViewportClient* Viewport = InWorld.GetGameViewport();
	if (!Page || !Viewport) { return; }
	Page->OnActivated.AddWeakLambda(this, [this](int32 Player, const FString& Id)
	{
		if (Id == TEXT("play")) { Page->SetText(TEXT("said"), TEXT("Here we go")); }
		if (Id == TEXT("options")) { Page->SetText(TEXT("said"), TEXT("Options it is")); }
		if (Id == TEXT("ready")) { Page->SetText(TEXT("state"), TEXT("Ready")); }
	});
	Page->Focus(1, TEXT("play"));
	Page->Focus(2, TEXT("name"));
	Widget = SNew(SRuinPage).Page(Page);
	Viewport->AddViewportWidgetContent(Widget.ToSharedRef());
	// Every player's gamepad goes to the page, each as their own.
	FSlateApplication::Get().SetAllUserFocus(Widget);
	if (APlayerController* Controller = InWorld.GetFirstPlayerController())
	{
		Controller->SetShowMouseCursor(true);
		FInputModeGameAndUI Mode;
		Mode.SetWidgetToFocus(Widget);
		Controller->SetInputMode(Mode);
	}
}

void URuinMenu::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	if (++Frames < SettledAfter || (!bSelftest && Shot.IsEmpty())) { return; }
	if (!Shot.IsEmpty() && Frames == SettledAfter)
	{
		FScreenshotRequest::RequestScreenshot(FPaths::ConvertRelativePathToFull(Shot), true, false);
		return;
	}
	if (Frames != SettledAfter + 10) { return; }
	bool bPassed = true;
	if (bSelftest)
	{
		FString File;
		FParse::Value(FCommandLine::Get(), TEXT("RuinReport="), File);
		const FString Report = RunRuinKitSelftest(File, bPassed);
		UE_LOG(LogRuinMenu, Display, TEXT("%s"), *Report);
		if (!File.IsEmpty()) { FFileHelper::SaveStringToFile(Report, *File); }
	}
	GLog->Flush();
	// At once: the engine's own way out forgets the number.
	FPlatformMisc::RequestExitWithStatus(true, bPassed ? 0 : 1);
}

TStatId URuinMenu::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(URuinMenu, STATGROUP_Tickables);
}

void URuinMenu::Deinitialize()
{
	if (const UWorld* World = GetWorld(); World && Widget && World->GetGameViewport())
	{
		World->GetGameViewport()->RemoveViewportWidgetContent(Widget.ToSharedRef());
	}
	Widget.Reset();
	Page.Reset();
	Super::Deinitialize();
}
