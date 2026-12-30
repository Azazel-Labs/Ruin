#include "FireflyFilm.h"

#include "Camera/PlayerCameraManager.h"
#include "Engine/World.h"
#include "HAL/FileManager.h"
#include "Misc/App.h"
#include "Misc/CommandLine.h"
#include "NiagaraComponent.h"
#include "UnrealClient.h"

#include "FireflyMenu.h"
#include "FireflyPlayer.h"
#include "FireflyTimes.h"

static constexpr int32 Rate = 30;

bool UFireflyFilm::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game;
}

bool UFireflyFilm::ShouldCreateSubsystem(UObject* Outer) const
{
	FString Set;
	return Super::ShouldCreateSubsystem(Outer) && FParse::Value(FCommandLine::Get(), TEXT("Making="), Set) == false
		&& (FParse::Value(FCommandLine::Get(), TEXT("FireflyFilm="), Set) || FFireflyTimes::Wanted());
}

TStatId UFireflyFilm::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(UFireflyFilm, STATGROUP_Tickables);
}

void UFireflyFilm::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	FParse::Value(FCommandLine::Get(), TEXT("FireflyFilm="), Folder);
	FParse::Value(FCommandLine::Get(), TEXT("FireflyFrom="), From);
	FParse::Value(FCommandLine::Get(), TEXT("FireflySeconds="), Seconds);
	FString At;
	if (FParse::Value(FCommandLine::Get(), TEXT("FireflyShots="), At, false))
	{
		TArray<FString> Each;
		At.ParseIntoArray(Each, TEXT(","));
		for (const FString& Time : Each)
		{
			Shots.Add(FCString::Atof(*Time));
		}
	}
	if (FFireflyTimes::Wanted()) { return; }
	IFileManager::Get().MakeDirectory(*Folder, true);
	// Each frame is a thirtieth of a second, however long it takes to draw and save.
	FApp::SetUseFixedTimeStep(true);
	FApp::SetFixedDeltaTime(1.0 / Rate);
	FMath::RandInit(7);
	FMath::SRandInit(7);
}

void UFireflyFilm::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Clock += DeltaTime;
	AFireflyPlayer* Player = Cast<AFireflyPlayer>(GetWorld()->GetFirstPlayerController());
	if (Player && Player->GetMenu())
	{
		Play(*Player->GetMenu(), *Player, DeltaTime);
	}
	if (FFireflyTimes::Wanted())
	{
		// -FirefliesOff is the same meadow without the swarm: the difference is what the swarm costs.
		if (UNiagaraComponent* Swarm = Player && Player->GetMenu() ? Player->GetMenu()->FindComponentByClass<UNiagaraComponent>() : nullptr; Swarm && Swarm->IsActive() && FParse::Param(FCommandLine::Get(), TEXT("FirefliesOff")))
		{
			Swarm->DeactivateImmediate();
		}
		FFireflyTimes::Follow(Clock, From, From + Seconds);
		return;
	}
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

void UFireflyFilm::Play(AFireflyMenu& Menu, AFireflyPlayer& Player, float DeltaTime)
{
	const auto At = [this, DeltaTime](double When) { return Clock >= When && Clock - DeltaTime < When; };
	const auto Tap = [&](double When, const FKey& Key)
	{
		if (At(When)) { Menu.Key(Key, true); }
		if (At(When + 0.12)) { Menu.Key(Key, false); }
	};
	Player.bHands = false;

	// The eye: low in the grass, then up in front of the menu, in among the letters, and back.
	struct FView { double When; FVector Stand, Look; };
	static const FView Views[] = {
		{ 0, FVector(330, 120, 62), FVector(0, 40, 78) },
		{ 3, FVector(318, 80, 74), FVector(0, 20, 96) },
		{ 8, FVector(262, 0, 146), FVector(0, 0, 147) },
		{ 13.5, FVector(262, 0, 146), FVector(0, 0, 147) },
		{ 17, FVector(92, 78, 152), FVector(0, 6, 158) },
		{ 19, FVector(96, 40, 150), FVector(0, -6, 156) },
		{ 22, FVector(262, 0, 146), FVector(0, 0, 147) },
		{ 1000, FVector(262, 0, 146), FVector(0, 0, 147) },
	};
	int32 Next = 1;
	while (Next < UE_ARRAY_COUNT(Views) - 1 && Views[Next].When < Clock) { ++Next; }
	const FView& A = Views[Next - 1];
	const FView& B = Views[Next];
	const float T = FMath::SmoothStep(0.f, 1.f, (float)((Clock - A.When) / (B.When - A.When)));
	Player.Stand = FMath::Lerp(A.Stand, B.Stand, T);
	Player.Look = FMath::Lerp(A.Look, B.Look, T);

	if (At(DeltaTime)) { Menu.Call(false, 0.01f); }
	if (At(2.6)) { Menu.Call(true, 3.2f); }

	// With a gamepad: down the list, and into the settings.
	Tap(9.2, EKeys::Gamepad_DPad_Down);
	Tap(10.4, EKeys::Gamepad_DPad_Down);
	Tap(11.6, EKeys::Gamepad_DPad_Down);
	Tap(13.0, EKeys::Gamepad_DPad_Up);
	Tap(23.0, EKeys::Gamepad_DPad_Down);
	Tap(24.0, EKeys::Gamepad_FaceButton_Bottom);
	const auto Slide = [&](double When, int32 Steps, const FKey& Way)
	{
		for (int32 Step = 0; Step < Steps; ++Step) { Tap(When + Step * 0.14, Way); }
	};
	// The moon goes out and comes up full, the fireflies thin out and come back, and the wind picks up.
	Slide(26.6, 12, EKeys::Gamepad_DPad_Left);
	Slide(30, 16, EKeys::Gamepad_DPad_Right);
	Tap(33, EKeys::Gamepad_DPad_Down);
	Slide(33.6, 13, EKeys::Gamepad_DPad_Left);
	Slide(37, 13, EKeys::Gamepad_DPad_Right);
	Tap(39.6, EKeys::Gamepad_DPad_Down);
	Slide(40.1, 13, EKeys::Gamepad_DPad_Right);
	Tap(45, EKeys::Gamepad_FaceButton_Right);

	// Then with a mouse, up to Begin.
	if (Clock > 48.6 && Clock < 53)
	{
		const FVector To = Menu.Find(Clock < 50.2 ? TEXT("leave") : TEXT("begin"));
		Hand = FMath::VInterpTo(Hand, To, DeltaTime, 3.2f);
		const FVector Eye = Player.PlayerCameraManager->GetCameraLocation();
		Menu.Point(Eye, (Hand - Eye).GetSafeNormal());
	}
	if (At(52.2)) { Menu.Press(true); }
	if (At(52.35)) { Menu.Press(false); }
	if (At(53)) { Menu.Unpoint(); }
}
