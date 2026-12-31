// Films the template's combat for the README: with -RuinFilm=folder on the command line, Manny walks to each enemy
// and fights it by himself, through the calls the controls make, and each frame is saved as a picture.
// -RuinFilmFrom= is the second to start at (0) and -RuinFilmSeconds= how many to film (16).

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "RuinFightFilm.generated.h"

class ACombatCharacter;

UCLASS()
class URuinFightFilm : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;

protected:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;

private:
	void Play(ACombatCharacter* Me, APlayerController* Player, float DeltaTime);

	FString Folder;
	float From = 0, Seconds = 16, Clock = 0, NextBlow = 0, ChargeUntil = 0;
	int32 Frame = 0, Blows = 0;
	bool bStarted = false;
};
