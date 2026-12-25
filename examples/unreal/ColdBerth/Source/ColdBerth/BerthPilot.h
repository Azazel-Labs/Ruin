// Who the player is: a salvage pilot, seen over the shoulder. There's nothing on the screen. Their health is a gauge down
// their spine, the charge of their tool is an arc on their back, and the rifle shows its rounds as they aim: each is a
// Ruin page on a panel of the plugin's.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Character.h"
#include "InputCoreTypes.h"
#include "BerthPilot.generated.h"

class ABerthKiosk;
class UPointLightComponent;
struct FBerthStat;
class UCameraComponent;
class URuinPanelComponent;
class URuinPointerComponent;
class USpringArmComponent;

UCLASS()
class ABerthPilot : public ACharacter
{
	GENERATED_BODY()

public:
	ABerthPilot();

	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;
	virtual void CalcCamera(float DeltaTime, FMinimalViewInfo& View) override;
	virtual float TakeDamage(float Damage, const FDamageEvent& Event, AController* By, AActor* Causer) override;

	/** Every key, mouse button and gamepad button and stick. Returns whether it was for something here. */
	bool Key(const FKey& Key, EInputEvent Event, float Amount);

	void SetAiming(bool bOn);
	void SetFiring(bool bOn);
	void Reload();
	/** Steps up to the kiosk in front of them, or away from it. */
	void Use();
	/** Whether they play with a gamepad. The kiosk is then used by moving its focus, and there's no pointer. */
	void SetPad(bool bOn);

	// What the store does to them, by a good's id.

	bool CanTake(const FString& Id) const;
	void Take(const FString& Id);
	/** What the store's row says of what they have of it already. */
	FString Has(const FString& Id) const;
	TArray<FBerthStat> Change(const FString& Id) const;

	float Health = 100;
	float MaxHealth = 100;
	/** What the tool on their back has left, from 0 to 1. */
	float Charge = 1;
	int32 Rounds = 32;
	int32 MagazineSize = 32;
	int32 Spare = 64;
	int32 Scrip = 2350;
	float ChargeSpeed = 0.05f;
	/** What they've picked up to sell, and the tools and parts they've bought. */
	TMap<FString, int32> Salvage = { { TEXT("copper"), 3 }, { TEXT("lens"), 1 }, { TEXT("core"), 1 } };
	TSet<FString> Owned;

	bool IsAiming() const { return bAiming; }
	bool IsShopping() const { return Kiosk.IsValid(); }
	ABerthKiosk* GetKiosk() const { return Kiosk.Get(); }
	URuinPointerComponent* GetPointer() const { return Pointer; }

	UPROPERTY(VisibleAnywhere)
	TObjectPtr<USpringArmComponent> Boom;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<UCameraComponent> Camera;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<USkeletalMeshComponent> Rifle;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPanelComponent> Spine;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPanelComponent> Coil;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPanelComponent> Ammo;

private:
	void Fire();
	void Show();
	/** Walks and looks with what's held down. */
	void Move(float DeltaTime);
	/** The kiosk in reach, that they face. */
	ABerthKiosk* FindKiosk() const;
	/** Puts Part on a bone, where it is in the pose the mesh was made in: At is from the pilot's feet, in cm. */
	void Wear(USceneComponent* Part, FName Bone, const FVector& At, const FRotator& Turn);

	UPROPERTY(VisibleAnywhere)
	TObjectPtr<URuinPointerComponent> Pointer;
	TWeakObjectPtr<ABerthKiosk> Kiosk;
	/** The last one they used, while the camera is on its way back. */
	TWeakObjectPtr<ABerthKiosk> Last;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<UPointLightComponent> Flash;
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Tracer;

	/** Starts or stops the pointer: there's one at the kiosk, with a mouse. */
	void SetPointer();

	bool bPad = false;
	bool bAiming = false;
	bool bFiring = false;
	float NextShot = 0;
	float ReloadLeft = 0;
	float Kick = 0;
	float SinceHurt = 10;
	/** 0 with the camera behind them, 1 with it at the kiosk. */
	float AtKiosk = 0;
};
