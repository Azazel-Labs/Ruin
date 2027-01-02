#pragma once

#include "CoreMinimal.h"
#include "RuinBindingSelftest.generated.h"

class UWorld;

UENUM()
enum class ERuinCheckMood : uint8
{
	Calm,
	Cross,
};

USTRUCT()
struct FRuinCheckThing
{
	GENERATED_BODY()

	UPROPERTY()
	FString Name;

	UPROPERTY()
	int32 Price = 0;

	/** What a packaged game has of a struct made in the editor, whose member is Weight. */
	UPROPERTY()
	int32 Weight_5_0123456789ABCDEF0123456789ABCDEF = 3;
};

UCLASS()
class URuinCheckBird : public UObject
{
	GENERATED_BODY()

public:
	UPROPERTY()
	FString Song = TEXT("coo");
};

/** A member of every kind that a page can show, and a function of every kind that it can call. */
UCLASS()
class URuinBindingCheck : public UObject
{
	GENERATED_BODY()

public:
	UPROPERTY()
	int32 MaxHealth = 60;

	UPROPERTY()
	float Speed = 0.1f;

	UPROPERTY()
	bool bOpen = true;

	/** One bit of a byte that it shares. */
	UPROPERTY()
	uint8 bLocked : 1 = false;

	UPROPERTY()
	uint8 bLit : 1 = true;

	UPROPERTY()
	uint8 Volume = 40;

	UPROPERTY()
	FName Place = TEXT("Quay");

	UPROPERTY()
	FText Title = FText::FromString(TEXT("Ada"));

	UPROPERTY()
	ERuinCheckMood Mood = ERuinCheckMood::Cross;

	UPROPERTY()
	FRuinCheckThing Best;

	UPROPERTY()
	TOptional<int32> Maybe;

	UPROPERTY()
	TObjectPtr<URuinCheckBird> Chosen;

	UPROPERTY()
	TArray<FRuinCheckThing> Things;

	UPROPERTY()
	TArray<int32> Numbers;

	UPROPERTY()
	TArray<TObjectPtr<URuinCheckBird>> Birds;

	UPROPERTY()
	TSet<FName> Tags;

	UPROPERTY()
	TMap<FName, int32> Prices;

	UPROPERTY()
	TMap<int32, FRuinCheckThing> Stock;

	UPROPERTY(Getter, Setter)
	FString Nick = TEXT("Al");

	const FString& GetNick() const { return Nick; }
	void SetNick(const FString& Now);

	UFUNCTION()
	int32 Total() const { return MaxHealth + Things.Num(); }

	UFUNCTION()
	FString Coins(int32 Count) const { return FString::Printf(TEXT("%dc"), Count); }

	/** It goes by MaxHealth, which the page doesn't give it. */
	UFUNCTION()
	bool Bears(int32 Hit) const { return Hit < MaxHealth; }

	UFUNCTION()
	static int32 Twice(int32 Number) { ++Asked; return Number * 2; }

	static inline int32 Asked = 0;

	UFUNCTION()
	void Drop(int32 Row);

	UFUNCTION()
	void Look(FRuinCheckThing Thing);

	UFUNCTION()
	void Inspect(const FRuinCheckThing& Thing);

	UFUNCTION()
	void Hear(URuinCheckBird* Bird);

	UFUNCTION()
	void Pick(int32 Number, ERuinCheckMood How, bool bSure);

	UFUNCTION()
	void Take(FName Key, FRuinCheckThing Thing);

	/** What the page says something is: how the check reads it. */
	UFUNCTION()
	void See(const FString& Text) { Did += Text + TEXT(";"); }

	FString Did;
};

/** Checks how a page finds an object's members, with no graphics card. Returns what went wrong, or nothing. */
FString CheckRuinBinding(UWorld* World);
