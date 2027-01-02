// Films the menu with nobody at the controls, for the clip in the README. It isn't there in a game that's played:
//
//     UnrealEditor-Cmd Fireflies.uproject -game -RenderOffscreen -ResX=1280 -ResY=720 -FireflyFilm=a/folder -FireflySeconds=30
//
// -FireflyShots=2.5,9 takes only the pictures at those seconds.

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "FireflyFilm.generated.h"

class AFireflyMenu;
class AFireflyPlayer;

UCLASS()
class UFireflyFilm : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;
	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;

private:
	/** What happens, by the clock. */
	void Play(AFireflyMenu& Menu, AFireflyPlayer& Player, float DeltaTime);

	FString Folder;
	/** The times to take a picture at, or every frame of a stretch when there are none. */
	TArray<float> Shots;
	float From = 0;
	float Seconds = 20;
	double Clock = 0;
	int32 Frame = 0;
	/** Where the pointer is, in the world. */
	FVector Hand = FVector(0, -90, 110);
};
