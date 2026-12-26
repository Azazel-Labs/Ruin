// The store: a counter with a projector in it, and Driftway's page on a curved panel above it. The page only shows things
// and says what was pressed; what there is, what it costs and what it does are here. The game goes on around it.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "BerthKiosk.generated.h"

class ABerthPilot;
class UPointLightComponent;
class URuinControlComponent;
class URuinPanelComponent;
class UStaticMeshComponent;

/** What a row of the page reads: `{{good.name}}`. */
USTRUCT()
struct FBerthRow
{
	GENERATED_BODY()

	UPROPERTY() FString Id;
	UPROPERTY() FString Name;
	UPROPERTY() FString Icon;
	UPROPERTY() FString Have;
	UPROPERTY() int32 Price = 0;
	UPROPERTY() bool Sell = false;
};

USTRUCT()
struct FBerthTab
{
	GENERATED_BODY()

	UPROPERTY() FString Id;
	UPROPERTY() FString Name;
};

/** What a good would change: from Now to After, of 1. */
USTRUCT()
struct FBerthStat
{
	GENERATED_BODY()

	UPROPERTY() FString Name;
	UPROPERTY() float Now = 0;
	UPROPERTY() float After = 0;
	UPROPERTY() FString Text;
};

USTRUCT()
struct FBerthPick
{
	GENERATED_BODY()

	UPROPERTY() FString Name;
	UPROPERTY() FString About;
	/** What its button says. */
	UPROPERTY() FString Deal;
	UPROPERTY() int32 Price = 0;
	UPROPERTY() bool Can = false;
};

UCLASS()
class ABerthKiosk : public AActor
{
	GENERATED_BODY()

public:
	ABerthKiosk();

	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;

	/** Someone steps up to it, or away. */
	void Open(ABerthPilot* For, bool bWithPad);
	void Close();
	/** Goes to the shelf before (-1) or after (1) this one. */
	void Turn(int32 By);
	/** Whether they use a gamepad: its buttons are in the page's hints, and a row has the focus where there'd be a pointer. */
	void SetPad(bool bOn);

	/** Where the camera is while it's used. */
	FTransform GetEye() const;
	/** Where its user stands. */
	FVector GetSpot() const;

	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPanelComponent> Panel;
	/** The lever and the button on its counter: the page's #dimmer and #pay. */
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinControlComponent> Lever;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinControlComponent> Pay;
	/** Where the lever's knob is at Share of its swing. */
	FVector KnobAt(float Share) const;

	/** The light it's thrown up with. */
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPanelComponent> Beam;
	/** What's printed beside the lever and the button. */
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPanelComponent> Labels;

private:
	/** The page's handlers. */
	void Look(const FString& Id);
	void Choose(const FString& Id);
	void Deal();
	void ShowShelf(const FString& Id);
	/** Gives the page what it shows, from what the pilot has now. */
	void Show();
	void ShowModel(const FString& Id);

	UPROPERTY(VisibleAnywhere)
	TObjectPtr<UPointLightComponent> Glow;
	/** The picked good, turning where the page has its box. */
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<USceneComponent> Model;
	UPROPERTY()
	TArray<TObjectPtr<UStaticMeshComponent>> Parts;

	TWeakObjectPtr<ABerthPilot> User;
	FString Shelf = TEXT("supplies");
	FString Picked;
	FString Modeled;
	FString Said;
	float SaidFor = 0;
	/** With a gamepad, focuses the row that's picked, once the page has it. */
	void FocusPicked();
	bool bPad = false;
	/** Whether there can be a deal for what's picked. */
	bool bCan = false;
	float Lit = 0;
	/** What the lever has the projector at, in hundredths. */
	float Light = 100;
	float Turned = 0;
};
