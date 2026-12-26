#include "BerthGameMode.h"

#include "Engine/World.h"
#include "GameFramework/PlayerStart.h"

#include "BerthDeck.h"
#include "BerthDrone.h"
#include "BerthKiosk.h"
#include "BerthPilot.h"
#include "BerthPlayer.h"

ABerthGameMode::ABerthGameMode()
{
	DefaultPawnClass = ABerthPilot::StaticClass();
	PlayerControllerClass = ABerthPlayer::StaticClass();
}

void ABerthGameMode::InitGame(const FString& Map, const FString& Options, FString& Error)
{
	Super::InitGame(Map, Options, Error);
	UWorld* World = GetWorld();
	World->SpawnActor<ABerthDeck>();
	World->SpawnActor<ABerthKiosk>(ABerthKiosk::StaticClass(), ABerthDeck::KioskPlace());
	World->SpawnActor<ABerthDrone>(FVector(ABerthDeck::Bay * 4.4f, 60, 190), FRotator(0, 180, 0));
}

AActor* ABerthGameMode::ChoosePlayerStart_Implementation(AController* Player)
{
	return GetWorld()->SpawnActor<APlayerStart>(FVector(-40, -30, 95), FRotator::ZeroRotator);
}
