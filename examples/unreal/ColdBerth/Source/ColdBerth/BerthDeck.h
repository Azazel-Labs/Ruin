// The deck the game is on: a corridor of six bays, with the berth and its kiosk at the end. All of it is boxes and
// cylinders, placed by the code.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "BerthDeck.generated.h"

class UInstancedStaticMeshComponent;
class UMaterialInterface;
class URectLightComponent;

UCLASS()
class ABerthDeck : public AActor
{
	GENERATED_BODY()

public:
	ABerthDeck();
	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;

	/** A bay's length, and the corridor's width and height, in cm. */
	static constexpr float Bay = 260;
	static constexpr float Width = 380;
	static constexpr float Height = 300;
	static constexpr int32 Bays = 6;
	/** Where the kiosk stands. */
	static FTransform KioskPlace();

private:
	void Put(const TCHAR* Shape, UMaterialInterface* Material, const FVector& At, const FVector& Size, const FRotator& Turn = FRotator::ZeroRotator);
	void Box(UMaterialInterface* Material, const FVector& At, const FVector& Size, const FRotator& Turn = FRotator::ZeroRotator)
	{
		Put(TEXT("Cube"), Material, At, Size, Turn);
	}
	void BuildBay(float X, int32 Index);
	void BuildBerth(float X);
	void Lamp(const FVector& At, const FRotator& Turn, const FLinearColor& Color, float Strength, FVector2D Size, bool bBad = false);

	/** One for each shape in each material. */
	UPROPERTY()
	TMap<FString, TObjectPtr<UInstancedStaticMeshComponent>> Sets;
	/** The lamps that are going. */
	UPROPERTY()
	TArray<TObjectPtr<URectLightComponent>> Bad;
	float Clock = 0;
};
