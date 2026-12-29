// An object of the game's that a page is bound to: FRuinPage::Bind finds what the page names in it. The selftest buys here.

#pragma once

#include "CoreMinimal.h"
#include "UObject/Object.h"
#include "RuinShop.generated.h"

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
class URuinShop : public UObject
{
	GENERATED_BODY()

public:
	UPROPERTY()
	int32 Gold = 25;

	UPROPERTY()
	TArray<FRuinShopItem> Items;

	UFUNCTION()
	void Buy(int32 Row)
	{
		Gold -= Items[Row].Price;
		Items.RemoveAt(Row);
	}
};
