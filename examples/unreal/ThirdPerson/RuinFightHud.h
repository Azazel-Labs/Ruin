// The Third Person template's combat, on a Ruin page (fight.html): the health of Manny and of who they fight, a name
// and health over each enemy, the hits where they land, combos and knockouts. It reads the template's characters and
// changes none of its code; their own life bars are hidden.

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "RuinFightHud.generated.h"

class ACombatEnemy;
class URuinView;

UCLASS()
class URuinFightHud : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;
	virtual void Deinitialize() override;

protected:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;

private:
	struct FFoe
	{
		TWeakObjectPtr<ACombatEnemy> Enemy;
		FString Name;
		float Health = 0;
	};

	void Manny();
	void Foes(float DeltaTime);
	void Hit(int32 Slot, const FVector& Where);
	void ShowFoe(int32 Slot);
	/** Where a place in the world is on the page, if it's on screen. */
	bool OnPage(const FVector& Place, FVector2D& Out) const;

	/** Each sends the page only what changed. */
	void Text(const FString& Id, const FString& To);
	void Class(const FString& Id, const TCHAR* Name, bool bOn);
	void Style(const FString& Id, const FString& To);
	/** Plays an animation again: `Count` elements have it, and take turns. */
	FString Again(const TCHAR* Id, int32& Turn, int32 Count = 2);

	UPROPERTY(Transient)
	TObjectPtr<URuinView> View;

	TArray<FFoe> Fighters;
	TMap<FString, FString> Shown;
	float MyHealth = -1;
	int32 Met = 0, Facing = INDEX_NONE, Knockouts = 0, Hits = 0;
	int32 Pops = 0, Slams = 0, KnockoutCalls = 0, Hurts = 0;
	float ComboLeft = 0;
};
