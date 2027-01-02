#include "RuinDemo.h"
#include "RuinBindingSelftest.h"
#include "RuinDemoCanvas.h"
#include "RuinCanvasSelftest.h"
#include "RuinControlSelftest.h"
#include "RuinPagesSelftest.h"
#include "RuinPanelSelftest.h"
#include "RuinReaderSelftest.h"
#include "RuinTranslationSelftest.h"

#include "Engine/GameViewportClient.h"
#include "Engine/StaticMesh.h"
#include "Engine/StaticMeshActor.h"
#include "Engine/World.h"
#include "Components/StaticMeshComponent.h"
#include "Framework/Application/SlateApplication.h"
#include "GameFramework/PlayerController.h"
#include "Misc/CommandLine.h"
#include "Misc/Paths.h"
#include "UnrealClient.h"
#include "Widgets/SWidget.h"

#include "Ferreal/RuinView.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinDemo, Log, All);

/** Frames drawn before the screenshot: the page and the scene settle first. */
static constexpr int32 ShotAfter = 30;
/** Frames drawn before the selftest runs, after the screenshot's. */
static constexpr int32 SelftestAfter = 40;

bool URuinDemo::ShouldCreateSubsystem(UObject* Outer) const
{
	// That's RuinShop.h's.
	return Super::ShouldCreateSubsystem(Outer) && !FParse::Param(FCommandLine::Get(), TEXT("RuinShop"));
}

bool URuinDemo::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game || WorldType == EWorldType::PIE;
}

void URuinDemo::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	bSelftest = FParse::Param(FCommandLine::Get(), TEXT("RuinSelftest"));
	FParse::Value(FCommandLine::Get(), TEXT("RuinShot="), Shot);

	// Something for the page to be over: a cube in front of the camera, turning.
	if (UStaticMesh* Mesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Cube.Cube")))
	{
		FActorSpawnParameters Spawn;
		Spawn.SpawnCollisionHandlingOverride = ESpawnActorCollisionHandlingMethod::AlwaysSpawn;
		AStaticMeshActor* Actor = InWorld.SpawnActor<AStaticMeshActor>(FVector(400.0, 0.0, 150.0), FRotator::ZeroRotator, Spawn);
		if (Actor)
		{
			Actor->SetMobility(EComponentMobility::Movable);
			Actor->GetStaticMeshComponent()->SetStaticMesh(Mesh);
			Cube = Actor;
		}
	}

	View = NewObject<URuinView>(this);
	View->SetDirectSlate((!bSelftest || FParse::Param(FCommandLine::Get(), TEXT("RuinDirect")))
		&& !FParse::Param(FCommandLine::Get(), TEXT("RuinTexture")));
	const FString Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TEXT("Pages/demo.html"));
	if (!View->OpenPage(Page))
	{
		UE_LOG(LogRuinDemo, Error, TEXT("Ruin: couldn't open %s"), *Page);
	}
	const uint64 CanvasNode = View->FindElement(TEXT("engine"));
	bCanvasPassed = CanvasNode > MAX_uint32 && View->FindElement(TEXT("missing-element")) == 0;
	View->SetCanvasRenderer(0, MakeRuinDemoCanvasRenderer(CanvasNode));
	if (UGameViewportClient* Viewport = InWorld.GetGameViewport())
	{
		if (FParse::Param(FCommandLine::Get(), TEXT("RuinSlateScale")))
		{
			View->TakeWidget()->SetRenderTransform(FSlateRenderTransform(FScale2D(.9f)));
		}
		View->AddToViewport(Viewport);
	}
	if (APlayerController* Player = InWorld.GetFirstPlayerController())
	{
		Player->SetShowMouseCursor(true);
		FInputModeGameAndUI Mode;
		Mode.SetHideCursorDuringCapture(false);
		Mode.SetLockMouseToViewportBehavior(EMouseLockMode::DoNotLock);
		Player->SetInputMode(Mode);
	}
}

/** Leaves with 0 when all passed, and 1 when not. */
static void ExitAfterChecks(bool bPassed)
{
	GLog->Flush();
	// A failure leaves at once, as the engine's own way out forgets the number. A pass takes that way: a crash there still shows.
	FPlatformMisc::RequestExitWithStatus(!bPassed, bPassed ? 0 : 1);
}

void URuinDemo::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	if (FParse::Param(FCommandLine::Get(), TEXT("RuinPanels")))
	{
		// What needs no picture, so it runs with -nullrhi too.
		static FString Pages, Reload;
		static bool bPages = false;
		bPages = bPages || CheckRuinPages(GetWorld(), Pages);
		if (!bPages || !CheckRuinReload(GetWorld(), Reload)) { return; }
		const FString Wrong = Pages + Reload + CheckRuinBinding(GetWorld()) + CheckRuinControls(GetWorld()) + CheckRuinPanels(GetWorld())
			+ CheckRuinReader(GetWorld());
		UE_LOG(LogRuinDemo, Display, TEXT("RUIN PANELS: %s"), Wrong.IsEmpty() ? TEXT("PASS") : *(TEXT("FAIL: ") + Wrong));
		ExitAfterChecks(Wrong.IsEmpty());
		return;
	}
	if (FParse::Param(FCommandLine::Get(), TEXT("RuinTranslation")))
	{
		const FString Wrong = CheckRuinTranslation();
		UE_LOG(LogRuinDemo, Display, TEXT("RUIN TRANSLATION: %s"), Wrong.IsEmpty() ? TEXT("PASS") : *(TEXT("FAIL: ") + Wrong));
		ExitAfterChecks(Wrong.IsEmpty());
		return;
	}
	Spin += DeltaTime * 45.0;
	if (Cube)
	{
		Cube->SetActorRotation(FRotator(Spin * 0.5, Spin, 0.0));
	}
	if (!View || (!bSelftest && Shot.IsEmpty()))
	{
		return;
	}
	++Frames;
	if (bSelftest && Frames == 19 && View->IsDirectSlate())
	{
		bDirectPassed = View->CheckDirectPresentation(FParse::Param(FCommandLine::Get(), TEXT("RuinSlateScale")));
	}
#if RUIN_INSPECTOR
	if (bSelftest)
	{
		// Exercise the generated C++ -> Rust input bridge and the real visible overlay slot.
		if (Frames == 20 || Frames == 24)
		{
			bInspectorShortcutPassed &= View->KeyOrPadInput(EKeys::W, FString(), ERuinPress::Down, 3);
			bInspectorShortcutPassed &= View->KeyOrPadInput(EKeys::W, FString(), ERuinPress::Held, 3);
			bInspectorShortcutPassed &= View->KeyOrPadInput(EKeys::W, FString(), ERuinPress::Up, 0);
		}
		if (Frames == 21 || Frames == 25)
		{
			bInspectorShortcutPassed &= View->GetRenderer(1).IsValid();
			bInspectorShortcutPassed &= !View->ReadPixels(1).IsEmpty();
		}
		if (Frames == 22)
		{
			// It opens picking: the first Escape stops that, the second closes it.
			for (int32 Press = 0; Press < 2; ++Press)
			{
				bInspectorShortcutPassed &= View->KeyOrPadInput(EKeys::Escape, FString(), ERuinPress::Down, 0);
				bInspectorShortcutPassed &= View->KeyOrPadInput(EKeys::Escape, FString(), ERuinPress::Up, 0);
			}
			bInspectorShortcutPassed &= View->GetTarget(1) == nullptr;
		}
	}
#endif
	if (Frames == ShotAfter && !Shot.IsEmpty())
	{
		// With the UI: the page is Slate content over the scene.
		FScreenshotRequest::RequestScreenshot(FPaths::ConvertRelativePathToFull(Shot), true, false);
		UE_LOG(LogRuinDemo, Display, TEXT("Ruin: screenshot to %s"), *Shot);
	}
	if (Frames != SelftestAfter)
	{
		return;
	}
	if (!bSelftest)
	{
		FPlatformMisc::RequestExitWithStatus(false, 0);
		return;
	}
	bCanvasPassed &= CheckRuinCanvasLifetime(View);
	// Isolated test slots, with the same GPU pattern that the Rust CPU reference generates.
	View->SetCanvasRenderer(180, MakeRuinDemoCanvasRenderer());
	View->SetCanvasRenderer(181, MakeRuinDemoCanvasRenderer());
	FString Report = View->RunSelftest();
	if (!bDirectPassed)
	{
		Report = TEXT("FAIL: direct Slate callback or unexpected presentation texture; ") + Report;
	}
	if (!bCanvasPassed)
	{
		Report = TEXT("FAIL: native canvas node lookup/lifetime; ") + Report;
	}
	if (const FString Binding = CheckRuinBinding(GetWorld()); !Binding.IsEmpty())
	{
		Report = TEXT("FAIL: ") + Binding + Report;
	}
	if (const FString Controls = CheckRuinControls(GetWorld()); !Controls.IsEmpty())
	{
		Report = TEXT("FAIL: ") + Controls + Report;
	}
	if (const FString Panels = CheckRuinPanels(GetWorld()); !Panels.IsEmpty())
	{
		Report = TEXT("FAIL: ") + Panels + Report;
	}
	if (const FString Reader = CheckRuinReader(GetWorld()); !Reader.IsEmpty())
	{
		Report = TEXT("FAIL: ") + Reader + Report;
	}
#if RUIN_INSPECTOR
	if (!bInspectorShortcutPassed)
	{
		Report = TEXT("FAIL: native inspector shortcut/target lifecycle; ") + Report;
	}
#endif
	const bool bPassed = Report.StartsWith(TEXT("PASS"));
	UE_LOG(LogRuinDemo, Display, TEXT("RUIN SELFTEST: %s"), *Report);
	// Also on stdout as one line, for a script reading the output without Unreal's log prefixes.
	FPlatformMisc::LocalPrint(*FString::Printf(TEXT("RUIN SELFTEST: %s\n"), bPassed ? TEXT("PASS") : TEXT("FAIL")));
	ExitAfterChecks(bPassed);
}

TStatId URuinDemo::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(URuinDemo, STATGROUP_Tickables);
}

void URuinDemo::Deinitialize()
{
	if (View)
	{
		View->RemoveFromViewport();
	}
	View = nullptr;
	Super::Deinitialize();
}
