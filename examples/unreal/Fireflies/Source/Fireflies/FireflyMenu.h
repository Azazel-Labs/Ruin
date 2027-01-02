// The menu: a Ruin page nobody sees, and the swarm that shows it.
//
// The page is a URuinPanelComponent that's hidden, so it lays out and takes the pointer and the gamepad as any panel does.
// It tells its shapes, the letters and lines on it, and each firefly has a place on one of them (FireflyHomes.h).
// Shaders/Swarm.hlsl is how it flies there.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "InputCoreTypes.h"
#include "FireflyHomes.h"
#include "FireflyMenu.generated.h"

class AFireflyMeadow;
class UNiagaraComponent;
class UPointLightComponent;
class URuinPanelComponent;

UCLASS()
class FIREFLIES_API AFireflyMenu : public AActor
{
	GENERATED_BODY()

public:
	AFireflyMenu();
	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;

	/** Calls the fireflies in from the meadow, or lets them go, over so many seconds. */
	void Call(bool bIn, float Over);
	/** Shows a screen of the page: title, settings or chapter. Begin and leave are what the title's buttons ask for. */
	void Go(const FString& To);

	/** The pointer, as a ray from the eye. */
	void Point(const FVector& From, const FVector& Way);
	void Unpoint();
	void Press(bool bDown);
	/** A key or a gamepad's button. The first of a gamepad gives the menu its focus. */
	bool Key(const FKey& Key, bool bDown);
	void Axis(const FKey& Key, float Value);

	URuinPanelComponent* GetPanel() const { return Panel; }
	/** The middle of an element, in the world. */
	FVector Find(const FString& Id) const;
	const FFireflyHomes& GetHomes() const { return *Homes; }

	/** Whether leaving only sends the fireflies away: a film of the menu goes on. */
	bool bStays = false;

	UPROPERTY()
	TObjectPtr<AFireflyMeadow> Meadow;

private:
	void Focus(const FString& Id);
	/** A ring through the swarm from a place on the page. */
	void Send(const FVector& From);

	UPROPERTY(VisibleAnywhere, Category = "Menu")
	TObjectPtr<URuinPanelComponent> Panel;
	UPROPERTY(VisibleAnywhere, Category = "Menu")
	TObjectPtr<UNiagaraComponent> Swarm;
	UPROPERTY()
	TArray<TObjectPtr<UPointLightComponent>> Lights;

	FString Screen = TEXT("title");
	/** The element that gets the focus once the page has it. */
	FString Wanted;
	int32 WantedIn = 0;
	float Gather = 0;
	float GatherTo = 0;
	float GatherSpeed = 1;
	FVector PointAt = FVector::ZeroVector;
	float Pointing = 0;
	float Moved = 0;
	float Stir = 0;
	bool bPointing = false;
	bool bPad = false;
	FVector2D PagePoint = FVector2D::ZeroVector;
	FVector PulseAt = FVector::ZeroVector;
	float PulseAge = 100;
	/** Seconds into the way from the title to the chapter's name and back, or less than 0. */
	float Beginning = -1;
	/** Seconds since it was told to leave, or less than 0. */
	float Leaving = -1;
	TUniquePtr<FFireflyHomes> Homes;
};
