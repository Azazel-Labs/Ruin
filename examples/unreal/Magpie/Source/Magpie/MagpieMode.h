// The room around the save menu: its light, its camera and who sits there.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "Engine/GameViewportClient.h"
#include "GameFramework/PlayerController.h"
#include "MagpieMode.generated.h"

class ACameraActor;
class AMagpieMenu;
class URectLightComponent;
class USkyLightComponent;

/** Someone at the deck, with a mouse, a keyboard or a gamepad. */
UCLASS()
class AMagpiePlayer : public APlayerController
{
	GENERATED_BODY()
public:
	AMagpiePlayer();
	virtual void BeginPlay() override;
	virtual void PlayerTick(float DeltaTime) override;
	virtual bool InputKey(const FInputKeyEventArgs& Args) override;
	UPROPERTY() TObjectPtr<AMagpieMenu> Menu;
	/** Whether the mouse is theirs. The film points by itself. */
	bool bHands = true;
private:
	FVector2D Mouse = FVector2D(-1, -1);
	/** Whether the mouse was used last. */
	bool bMouse = false;
};

/** Gives the letters typed to the card with the CSS, as the player's keyboard has them. */
UCLASS()
class UMagpieViewport : public UGameViewportClient
{
	GENERATED_BODY()
public:
	virtual bool InputChar(FViewport* On, int32 Controller, TCHAR Letter) override;
};

UCLASS()
class AMagpieMode : public AGameModeBase
{
	GENERATED_BODY()
public:
	AMagpieMode();
	virtual void StartPlay() override;
	virtual void Tick(float DeltaTime) override;
private:
	struct FView { FVector Stand, Look; };
	void Light();
	void Film(float DeltaTime);
	UPROPERTY() TObjectPtr<AMagpieMenu> Menu;
	UPROPERTY() TObjectPtr<ACameraActor> Eye;
	UPROPERTY() TArray<TObjectPtr<URectLightComponent>> Lamps;
	UPROPERTY() TObjectPtr<USkyLightComponent> Sky;
	TArray<float> Bright;
	FView Seen{ FVector::ZeroVector, FVector::ZeroVector };
	TArray<double> Shots;
	FString Folder;
	/** The film's time starts when everything's there. */
	double Clock = 0;
	int32 Frame = 0;
	FVector Aim = FVector::ZeroVector;
	/** Goes through the film without pictures, and then tries a gamepad: for a check without a graphics card. */
	bool bDry = false;
};
