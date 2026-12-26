#include "RuinFightFilm.h"

#include "CombatCharacter.h"
#include "CombatEnemy.h"
#include "CombatEnemySpawner.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "GameFramework/HUD.h"
#include "GameFramework/PlayerController.h"
#include "GameFramework/SpringArmComponent.h"
#include "HAL/FileManager.h"
#include "Misc/App.h"
#include "Misc/CommandLine.h"
#include "NavigationPath.h"
#include "NavigationSystem.h"
#include "UnrealClient.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinFilm, Log, All);

static constexpr int32 Rate = 30;
/** How far a blow reaches, in cm. */
static constexpr float Reach = 165;
/** In the middle of the arena, looking at where the enemies come in. */
static const FVector ArenaMiddle(1500, 1750, 320);

bool URuinFightFilm::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game;
}

bool URuinFightFilm::ShouldCreateSubsystem(UObject* Outer) const
{
	FString Set;
	return Super::ShouldCreateSubsystem(Outer) && FParse::Value(FCommandLine::Get(), TEXT("RuinFilm="), Set);
}

void URuinFightFilm::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	FParse::Value(FCommandLine::Get(), TEXT("RuinFilm="), Folder);
	FParse::Value(FCommandLine::Get(), TEXT("RuinFilmFrom="), From);
	FParse::Value(FCommandLine::Get(), TEXT("RuinFilmSeconds="), Seconds);
	IFileManager::Get().MakeDirectory(*Folder, true);
	// Each frame is a thirtieth of a second, however long it takes to draw and save.
	FApp::SetUseFixedTimeStep(true);
	FApp::SetFixedDeltaTime(1.0 / Rate);
	FMath::RandInit(7);
	FMath::SRandInit(7);
	for (TActorIterator<AActor> It(&InWorld); It; ++It)
	{
		if (It->IsA<ACombatEnemySpawner>() || It->IsA<ACombatEnemy>() || It->IsA<ACombatCharacter>())
		{
			UE_LOG(LogRuinFilm, Display, TEXT("%s at %s"), *It->GetName(), *It->GetActorLocation().ToCompactString());
		}
	}
}

void URuinFightFilm::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Clock += DeltaTime;
	APlayerController* Player = GetWorld()->GetFirstPlayerController();
	if (ACombatCharacter* Me = Player ? Cast<ACombatCharacter>(Player->GetPawn()) : nullptr)
	{
		Play(Me, Player, DeltaTime);
	}
	if (Clock < From)
	{
		return;
	}
	if (Frame >= Seconds * Rate)
	{
		FPlatformMisc::RequestExit(false);
		return;
	}
	// With the UI: the page is Slate content over the scene.
	FScreenshotRequest::RequestScreenshot(FString::Printf(TEXT("%s/%05d.png"), *Folder, Frame++), true, false);
}

void URuinFightFilm::Play(ACombatCharacter* Me, APlayerController* Player, float DeltaTime)
{
	if (!bStarted)
	{
		bStarted = true;
		Me->SetActorLocation(ArenaMiddle, false, nullptr, ETeleportType::TeleportPhysics);
		Player->SetControlRotation(FRotator(-10, 0, 0));
		// What walking into the arena does.
		for (TActorIterator<ACombatEnemySpawner> It(GetWorld()); It; ++It)
		{
			It->ActivateInteraction(Me);
		}
	}
	// Far enough back for a film to show the whole fight.
	Me->GetCameraBoom()->TargetArmLength = 230;
	if (AHUD* Hud = Player->GetHUD())
	{
		// What the enemies are thinking, which the template writes over them in a development build.
		Hud->RemoveAllDebugStrings();
	}
	const FVector Here = Me->GetActorLocation();
	const auto Far = [&](const AActor* To) { return FVector::Dist2D(Here, To->GetActorLocation()); };

	// The nearest enemy.
	const ACombatEnemy* Foe = nullptr;
	for (TActorIterator<ACombatEnemy> It(GetWorld()); It; ++It)
	{
		if (It->CurrentHP > 0 && (!Foe || Far(*It) < Far(Foe)))
		{
			Foe = *It;
		}
	}
	if (!Foe)
	{
		return;
	}

	FVector Next = Foe->GetActorLocation();
	if (const UNavigationPath* Path = UNavigationSystemV1::FindPathToLocationSynchronously(GetWorld(), Here, Next, Me))
	{
		if (Path->PathPoints.Num() > 1)
		{
			Next = Path->PathPoints[1];
		}
	}
	const FVector Way = (Next - Here).GetSafeNormal2D();
	const FVector Toward = (Foe->GetActorLocation() - Here).GetSafeNormal2D();

	// The camera looks a little past the shoulder, at the fight, and turns no faster than a hand would.
	const FRotator Look(-14, Toward.Rotation().Yaw - 14, 0);
	Player->SetControlRotation(FMath::RInterpTo(Player->GetControlRotation(), Look, DeltaTime, 2.4f));

	if (Far(Foe) > Reach)
	{
		const FVector Forward = FRotationMatrix(FRotator(0, Player->GetControlRotation().Yaw, 0)).GetUnitAxis(EAxis::X);
		const FVector Right = FRotationMatrix(FRotator(0, Player->GetControlRotation().Yaw, 0)).GetUnitAxis(EAxis::Y);
		Me->DoMove(FVector::DotProduct(Way, Right), FVector::DotProduct(Way, Forward));
	}
	else
	{
		Me->SetActorRotation(FMath::RInterpTo(Me->GetActorRotation(), FRotator(0, Toward.Rotation().Yaw, 0), DeltaTime, 12));
	}

	if (ChargeUntil > 0)
	{
		if (Clock >= ChargeUntil)
		{
			Me->DoChargedAttackEnd();
			ChargeUntil = 0;
			NextBlow = Clock + 0.8f;
		}
	}
	else if (Far(Foe) < Reach + 25 && Clock >= NextBlow)
	{
		// Every sixth blow is the slow, heavy one.
		if (++Blows % 6 == 0)
		{
			Me->DoChargedAttackStart();
			ChargeUntil = Clock + 0.9f;
		}
		else
		{
			Me->DoComboAttackStart();
			NextBlow = Clock + 0.3f;
		}
	}
}

TStatId URuinFightFilm::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(URuinFightFilm, STATGROUP_Tickables);
}
