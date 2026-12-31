// Films the game with nobody at the controls, for the pictures in the README. It isn't there in a game that's played:
//
//     UnrealEditor-Cmd ColdBerth.uproject -game -RenderOffscreen -ResX=1280 -ResY=720 -BerthFilm=a/folder -BerthSeconds=30
//
// -BerthShots=2.5,9 takes only the pictures at those seconds. -BerthCsv=600 takes none: from BerthFrom it stops the clock and
// has Unreal write down what that many frames took, and then one of them pass by pass in its log.

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "BerthFilm.generated.h"

class ABerthDrone;
class ABerthKiosk;
class ABerthPilot;

UCLASS()
class UBerthFilm : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;
	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;

private:
	/** What the player does, by the clock. */
	void Play(ABerthPilot& Me, APlayerController& Player, float DeltaTime);

	FString Folder;
	/** The times to take a picture at, or every frame of a stretch when there are none. */
	TArray<float> Shots;
	float From = 0;
	float Seconds = 20;
	double Clock = 0;
	int32 Frame = 0;
	int32 CsvFrames = 0;

	/** At the kiosk: moves the pointer to the middle of an element by At, and presses there. */
	void Point(ABerthPilot& Me, const FString& Id, double At, bool bPress = true);
	/** At the kiosk: works the lever and the button on its counter, In seconds after stepping up to it. */
	void Work(ABerthPilot& Me, double In, float DeltaTime);
	FVector2D PointerAt = FVector2D(1000, 700);
	double FightSince = 0;
	double KioskSince = -1;
	/** Played with a gamepad, unless -BerthMouse is there. */
	bool bPad = false;
	double DeadSince = -1;
};
