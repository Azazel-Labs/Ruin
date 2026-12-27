#include "FireflyPlayer.h"

#include "Camera/CameraActor.h"
#include "Camera/CameraComponent.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "GameFramework/PlayerStart.h"
#include "GameFramework/SpectatorPawn.h"
#include "Modules/ModuleManager.h"

#include "FireflyMeadow.h"
#include "FireflyMenu.h"

IMPLEMENT_PRIMARY_GAME_MODULE(FDefaultGameModuleImpl, Fireflies, "Fireflies");

AFireflyPlayer::AFireflyPlayer()
{
	bShowMouseCursor = true;
	bAutoManageActiveCameraTarget = false;
}

void AFireflyPlayer::BeginPlay()
{
	Super::BeginPlay();
	FInputModeGameAndUI Mode;
	Mode.SetHideCursorDuringCapture(false);
	SetInputMode(Mode);
	Eye = GetWorld()->SpawnActor<ACameraActor>(Stand, FRotator(0, 180, 0));
	Eye->GetCameraComponent()->SetFieldOfView(60);
	Eye->GetCameraComponent()->bConstrainAspectRatio = false;
	SetViewTarget(Eye);
}

AFireflyMenu* AFireflyPlayer::GetMenu()
{
	if (!Menu)
	{
		TActorIterator<AFireflyMenu> It(GetWorld());
		Menu = It ? *It : nullptr;
	}
	return Menu;
}

void AFireflyPlayer::PlayerTick(float DeltaTime)
{
	Super::PlayerTick(DeltaTime);
	Clock += DeltaTime;
	FVector2D Toward = FVector2D::ZeroVector;
	float X = 0, Y = 0;
	if (bHands && GetMenu() && GetMousePosition(X, Y))
	{
		int32 Width = 1, Height = 1;
		GetViewportSize(Width, Height);
		Toward = FVector2D(X / FMath::Max(Width, 1), Y / FMath::Max(Height, 1)) * 2 - FVector2D(1, 1);
		const FVector2D Now(X, Y);
		FVector From, Way;
		// Only a mouse that moves takes the menu back from a gamepad.
		if (Now != Mouse && DeprojectScreenPositionToWorld(X, Y, From, Way))
		{
			Menu->Point(From, Way);
		}
		Mouse = Now;
	}
	Lean = FMath::Vector2DInterpTo(Lean, Toward, DeltaTime, 1.6f);
	if (Eye)
	{
		const FVector Drift(0, 5 * FMath::Sin(Clock * 0.31), 2.4 * FMath::Sin(Clock * 0.23 + 1));
		const FVector At = Stand + Drift + FVector(0, -Lean.X * 14, -Lean.Y * 7);
		Eye->SetActorLocationAndRotation(At, (Look - At).Rotation());
	}
}

bool AFireflyPlayer::InputKey(const FInputKeyEventArgs& Args)
{
	const bool bTaken = Super::InputKey(Args);
	if (!GetMenu())
	{
		return bTaken;
	}
	if (Args.Key == EKeys::LeftMouseButton)
	{
		if (Args.Event == IE_Pressed || Args.Event == IE_Released)
		{
			Menu->Press(Args.Event == IE_Pressed);
		}
		return true;
	}
	if (Args.Key.IsAnalog())
	{
		if (Args.Key.IsGamepadKey())
		{
			Menu->Axis(Args.Key, Args.AmountDepressed);
		}
		return bTaken;
	}
	if (!Args.Key.IsMouseButton() && (Args.Event == IE_Pressed || Args.Event == IE_Released))
	{
		return Menu->Key(Args.Key, Args.Event == IE_Pressed) || bTaken;
	}
	return bTaken;
}

AFireflyGameMode::AFireflyGameMode()
{
	PlayerControllerClass = AFireflyPlayer::StaticClass();
	DefaultPawnClass = nullptr;
}

void AFireflyGameMode::InitGame(const FString& Map, const FString& Options, FString& Error)
{
	Super::InitGame(Map, Options, Error);
	AFireflyMeadow* Meadow = GetWorld()->SpawnActor<AFireflyMeadow>();
	AFireflyMenu* Menu = GetWorld()->SpawnActor<AFireflyMenu>(FVector(0, 0, 152), FRotator::ZeroRotator);
	Menu->Meadow = Meadow;
}

AActor* AFireflyGameMode::ChoosePlayerStart_Implementation(AController* Player)
{
	return GetWorld()->SpawnActor<APlayerStart>(FVector(262, 0, 146), FRotator(0, 180, 0));
}
