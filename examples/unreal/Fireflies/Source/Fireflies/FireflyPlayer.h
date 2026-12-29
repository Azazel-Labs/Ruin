// The game: a meadow, the menu in it, and someone who looks at it with a mouse, a keyboard or a gamepad.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "GameFramework/PlayerController.h"
#include "FireflyPlayer.generated.h"

class ACameraActor;
class AFireflyMenu;

UCLASS()
class AFireflyPlayer : public APlayerController
{
	GENERATED_BODY()

public:
	AFireflyPlayer();
	virtual void BeginPlay() override;
	virtual void PlayerTick(float DeltaTime) override;
	virtual bool InputKey(const FInputKeyEventArgs& Args) override;

	/** Where the eye is and what it looks at. It drifts a little by itself, and leans toward the pointer. */
	FVector Stand = FVector(262, 0, 146);
	FVector Look = FVector(0, 0, 147);
	/** Whether the mouse is the player's. The film points by itself. */
	bool bHands = true;

	AFireflyMenu* GetMenu();

private:
	UPROPERTY()
	TObjectPtr<ACameraActor> Eye;
	UPROPERTY()
	TObjectPtr<AFireflyMenu> Menu;
	FVector2D Lean = FVector2D::ZeroVector;
	FVector2D Mouse = FVector2D(-1, -1);
	double Clock = 0;
};

UCLASS()
class AFireflyGameMode : public AGameModeBase
{
	GENERATED_BODY()

public:
	AFireflyGameMode();
	virtual void InitGame(const FString& Map, const FString& Options, FString& Error) override;
	virtual AActor* ChoosePlayerStart_Implementation(AController* Player) override;
};
