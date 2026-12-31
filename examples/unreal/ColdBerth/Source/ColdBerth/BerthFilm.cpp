#include "BerthFilm.h"

#include "Camera/PlayerCameraManager.h"
#include "Engine/Engine.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "GameFramework/PlayerController.h"
#include "HAL/FileManager.h"
#include "Misc/App.h"
#include "Misc/CommandLine.h"
#include "ProfilingDebugging/CsvProfiler.h"
#include "UnrealClient.h"

#include "BerthDeck.h"
#include "BerthDrone.h"
#include "BerthKiosk.h"
#include "BerthPilot.h"
#include "Ferreal/RuinView.h"
#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"
#include "RuinPointerComponent.h"

static constexpr int32 Rate = 30;

bool UBerthFilm::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game;
}

bool UBerthFilm::ShouldCreateSubsystem(UObject* Outer) const
{
	FString Set;
	return Super::ShouldCreateSubsystem(Outer) && FParse::Value(FCommandLine::Get(), TEXT("BerthFilm="), Set);
}

void UBerthFilm::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	FParse::Value(FCommandLine::Get(), TEXT("BerthFilm="), Folder);
	FParse::Value(FCommandLine::Get(), TEXT("BerthFrom="), From);
	FParse::Value(FCommandLine::Get(), TEXT("BerthSeconds="), Seconds);
	FParse::Value(FCommandLine::Get(), TEXT("BerthCsv="), CsvFrames);
	bPad = !FParse::Param(FCommandLine::Get(), TEXT("BerthMouse"));
	FString At;
	if (FParse::Value(FCommandLine::Get(), TEXT("BerthShots="), At, false))
	{
		TArray<FString> Each;
		At.ParseIntoArray(Each, TEXT(","));
		for (const FString& Time : Each)
		{
			Shots.Add(FCString::Atof(*Time));
		}
	}
	IFileManager::Get().MakeDirectory(*Folder, true);
	// Each frame is a thirtieth of a second, however long it takes to draw and save.
	FApp::SetUseFixedTimeStep(true);
	FApp::SetFixedDeltaTime(1.0 / Rate);
	FMath::RandInit(7);
	FMath::SRandInit(7);
}

void UBerthFilm::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
#if CSV_PROFILER
	if (CsvFrames > 0 && Clock >= From)
	{
		// Some to settle, then the ones that count.
		if (++Frame == 120) { FCsvProfiler::Get()->BeginCapture(CsvFrames, Folder, TEXT("frames.csv")); }
		// One frame pass by pass, in the log.
		if (Frame == 120 + CsvFrames + 20) { GEngine->Exec(GetWorld(), TEXT("ProfileGPU")); }
		if (Frame > 120 + CsvFrames + 60 && !FCsvProfiler::Get()->IsCapturing()) { FPlatformMisc::RequestExit(false); }
		return;
	}
#endif
	Clock += DeltaTime;
	APlayerController* Player = GetWorld()->GetFirstPlayerController();
	if (ABerthPilot* Me = Player ? Cast<ABerthPilot>(Player->GetPawn()) : nullptr)
	{
		Play(*Me, *Player, DeltaTime);
	}
	if (CsvFrames > 0) { return; }
	const bool bShots = !Shots.IsEmpty();
	if (Frame >= (bShots ? Shots.Num() : FMath::RoundToInt(Seconds * Rate)))
	{
		// The last picture is saved a frame after it's asked for.
		if (!FScreenshotRequest::IsScreenshotRequested())
		{
			FPlatformMisc::RequestExit(false);
		}
		return;
	}
	if (Clock >= (bShots ? Shots[Frame] : From))
	{
		FScreenshotRequest::RequestScreenshot(FString::Printf(TEXT("%s/%05d.png"), *Folder, Frame++), true, false);
	}
}

void UBerthFilm::Play(ABerthPilot& Me, APlayerController& Player, float DeltaTime)
{
	const auto Now = [this, DeltaTime](double Since, double At) { return Clock - Since >= At && Clock - Since - DeltaTime < At; };
	ABerthDrone* Drone = nullptr;
	for (TActorIterator<ABerthDrone> It(GetWorld()); It; ++It)
	{
		Drone = It->IsAlive() ? *It : Drone;
	}
	const auto Look = [&](const FVector& At, float Speed)
	{
		const FRotator Want = (At - Player.PlayerCameraManager->GetCameraLocation()).Rotation();
		Player.SetControlRotation(FMath::RInterpTo(Player.GetControlRotation(), Want, DeltaTime, Speed));
	};

	if (Drone)
	{
		const float Far = FVector::Dist2D(Drone->GetActorLocation(), Me.GetActorLocation());
		if (Far > 420)
		{
			// Down the corridor, to it.
			Look(FVector(ABerthDeck::Bay * ABerthDeck::Bays, 0, 150), 1.5f);
			Me.AddMovementInput(FVector::ForwardVector, 0.8f);
			FightSince = Clock;
			return;
		}
		// Hit once before the rifle is up, then back at it, in bursts.
		const double In = Clock - FightSince;
		Me.SetAiming(In > 1.5);
		Look(Drone->GetHeart(), In > 1.5 ? 7 : 2.5f);
		Me.SetFiring(In > 3.2 && FMath::Fmod(In, 1.3) < 0.55);
		Me.AddMovementInput(-FVector::ForwardVector, In < 1.5 ? 0.25f : 0);
		return;
	}
	if (DeadSince < 0)
	{
		DeadSince = Clock;
		Me.SetFiring(false);
	}
	if (Now(DeadSince, 0.6))
	{
		Me.Reload();
	}
	if (Clock - DeadSince < 2.4)
	{
		return;
	}
	Me.SetAiming(false);
	if (!Me.IsShopping() && KioskSince < 0)
	{
		const FTransform Kiosk = ABerthDeck::KioskPlace();
		const FVector Before = Kiosk.TransformPosition(FVector(170, 60, 0));
		Look(Kiosk.TransformPosition(FVector(0, 0, 150)), 2);
		if (FVector::Dist2D(Before, Me.GetActorLocation()) > 45)
		{
			Me.AddMovementInput((Before - Me.GetActorLocation()).GetSafeNormal2D(), 0.9f);
			return;
		}
		const FKey Button = bPad ? EKeys::Gamepad_FaceButton_Bottom : EKeys::E;
		Me.Key(Button, IE_Pressed, 1);
		KioskSince = Clock;
		if (ABerthKiosk* Opened = bPad ? Me.GetKiosk() : nullptr)
		{
			// Nobody holds the gamepad that plays here, so this says which it is.
			for (URuinPanelComponent* Each : { Opened->Panel.Get(), Opened->Labels.Get() }) { Each->GetView()->UseGamepad(TEXT("Xbox")); }
		}
	}
	if (KioskSince < 0)
	{
		return;
	}
	if (!bPad) { Me.GetPointer()->From = ERuinPointerFrom::Ray; }
	const double In = Clock - KioskSince;
	if (bPad)
	{
		// Let go of after the store has opened, as a thumb does: that buys nothing.
		if (Now(KioskSince, 0.15)) { Me.Key(EKeys::Gamepad_FaceButton_Bottom, IE_Released, 0); }
		// Down to the gel, buy; the shelf before the first is the last, Sell; down to the core, sell it; and away.
		const TPair<double, FKey> Presses[] = { { 1.6, EKeys::Gamepad_DPad_Down }, { 2.6, EKeys::Gamepad_FaceButton_Bottom },
			{ 4.4, EKeys::Gamepad_LeftShoulder }, { 5.4, EKeys::Gamepad_DPad_Down }, { 6.0, EKeys::Gamepad_DPad_Down },
			{ 7.2, EKeys::Gamepad_FaceButton_Bottom }, { 9.2, EKeys::Gamepad_LeftShoulder }, { 10.4, EKeys::Gamepad_FaceButton_Bottom },
			{ 11.6, EKeys::Gamepad_LeftShoulder }, { 12.0, EKeys::Gamepad_LeftShoulder },
			{ 12.8, EKeys::Gamepad_DPad_Right }, { 16.6, EKeys::Gamepad_DPad_Right }, { 17.6, EKeys::Gamepad_FaceButton_Bottom },
			{ 19.4, EKeys::Gamepad_FaceButton_Right } };
		const double T = Clock - KioskSince;
		if (T > 13.4 && T < 16.4) { Me.Key(EKeys::Gamepad_LeftX, IE_Axis, T < 14.3 ? 0.9f : T < 14.6 ? 0 : T < 15.9 ? -1 : 0); }
		for (const auto& [At, Button] : Presses)
		{
			if (Now(KioskSince, At)) { Me.Key(Button, IE_Pressed, 1); }
			if (Now(KioskSince, At + 0.1)) { Me.Key(Button, IE_Released, 0); }
		}
		return;
	}
	if (In < 1.6) { Point(Me, TEXT("good-rounds"), 1.6, false); }
	else if (In < 2.8) { Point(Me, TEXT("good-gel"), 2.4); }
	else if (In < 4.6) { Point(Me, TEXT("deal"), 3.9); }
	else if (In < 6.2) { Point(Me, TEXT("tab-sell"), 5.5); }
	else if (In < 7.6) { Point(Me, TEXT("good-core"), 7.0); }
	else if (In < 9.2) { Point(Me, TEXT("deal"), 8.5); }
	else if (In < 10.8) { Point(Me, TEXT("tab-suit"), 10.0); }
	else if (In < 13) { Point(Me, TEXT("deal"), 12.0); }
	else if (In < 15) { Point(Me, TEXT("tab-supplies"), 13.8); }
	else if (In < 19.4) { Work(Me, In, DeltaTime); }
	if (Now(KioskSince, 20.6))
	{
		Me.Use();
	}
}

void UBerthFilm::Point(ABerthPilot& Me, const FString& Id, double At, bool bPress)
{
	ABerthKiosk* Kiosk = Me.GetKiosk();
	FBox2D Where;
	if (!Kiosk || !Kiosk->Panel->GetView()->GetElementRect(Id, Where))
	{
		return;
	}
	// As a hand moves it: slower as it gets there, and there a little before it presses.
	const double Left = At - 0.12 - (Clock - KioskSince);
	const FVector2D To = Where.GetCenter() + FVector2D(Where.GetSize().X * 0.12, 4);
	PointerAt = Left <= 0 ? To : FMath::Lerp(PointerAt, To, FMath::Clamp(3.2 / (Left * Rate + 3.2), 0.0, 1.0));
	const FVector Eye = Kiosk->GetEye().GetLocation();
	Me.GetPointer()->SetRay(Eye, Kiosk->Panel->PointInWorld(PointerAt) - Eye);
	if (bPress)
	{
		const double In = Clock - KioskSince;
		const double Step = 1.0 / Rate;
		if (In >= At && In < At + Step) { Me.GetPointer()->Press(0, ERuinPress::Down); }
		if (In >= At + 0.1 && In < At + 0.1 + Step) { Me.GetPointer()->Press(0, ERuinPress::Up); }
	}
}

void UBerthFilm::Work(ABerthPilot& Me, double In, float DeltaTime)
{
	ABerthKiosk* Kiosk = Me.GetKiosk();
	if (!Kiosk)
	{
		return;
	}
	// To the lever, up with the light and down again, and to the button.
	const auto Between = [In](double Since, double Until) { return (float)FMath::SmoothStep(Since, Until, In); };
	const float Start = 0.55f;
	const FVector Knob = Kiosk->KnobAt(Start + (0.97f - Start) * Between(15.9, 16.7) - 0.75f * Between(17.0, 17.9));
	const FVector Reached = FMath::Lerp(Kiosk->Panel->PointInWorld(PointerAt), Knob, Between(14.9, 15.6));
	const FVector At = FMath::Lerp(Reached, Kiosk->Pay->GetComponentTransform().TransformPosition(FVector(0, 0, 4)), Between(18.1, 18.7));
	const FVector Eye = Kiosk->GetEye().GetLocation();
	Me.GetPointer()->SetRay(Eye, At - Eye);
	const auto Now = [&](double Time) { return In >= Time && In - DeltaTime < Time; };
	if (Now(15.8) || Now(18.9)) { Me.GetPointer()->Press(0, ERuinPress::Down); }
	if (Now(18.0) || Now(19.05)) { Me.GetPointer()->Press(0, ERuinPress::Up); }
}

TStatId UBerthFilm::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(UBerthFilm, STATGROUP_Tickables);
}
