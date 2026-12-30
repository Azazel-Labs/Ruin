#pragma once

#include "CoreMinimal.h"
#include "GameFramework/GameModeBase.h"
#include "BerthGameMode.generated.h"

/** Puts the deck, its kiosk, a drone and the pilot in an empty map. */
UCLASS()
class ABerthGameMode : public AGameModeBase
{
	GENERATED_BODY()

public:
	ABerthGameMode();
	virtual void InitGame(const FString& Map, const FString& Options, FString& Error) override;
	virtual AActor* ChoosePlayerStart_Implementation(AController* Player) override;
};
