// A shop as a page over the game, Pages/shop.html, which finds all it shows and calls here by name. Run with -RuinShop.

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "RuinShop.generated.h"

class URuinViewBase;

USTRUCT()
struct FRuinShopItem
{
	GENERATED_BODY()

	UPROPERTY()
	FString Name;

	UPROPERTY()
	int32 Price = 0;
};

UCLASS()
class URuinShop : public UWorldSubsystem
{
	GENERATED_BODY()

public:
	UPROPERTY()
	int32 Gold = 25;

	UPROPERTY()
	TArray<FRuinShopItem> Items;

	UFUNCTION()
	void Buy(int32 Row);

	UFUNCTION()
	void Leave();

	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;

private:
	UPROPERTY(Transient)
	TObjectPtr<URuinViewBase> Page;
};
