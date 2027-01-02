// Where the fireflies live: long grass at night, a line of trees, mist, stars and a moon. All of it is made here and in
// Scripts/make_look.py, so there's no art to load.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "FireflyMeadow.generated.h"

class UDirectionalLightComponent;
class UExponentialHeightFogComponent;
class UInstancedStaticMeshComponent;
class UMaterialInstanceDynamic;
class UPostProcessComponent;
class USkyLightComponent;
class UStaticMesh;
class UStaticMeshComponent;

UCLASS()
class AFireflyMeadow : public AActor
{
	GENERATED_BODY()

public:
	AFireflyMeadow();
	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;

	/** From 0 to 1, as the settings have them. */
	float Moon = 0.6f;
	float Wind = 0.35f;

private:
	/** A tuft of blades, about 45 cm tall, bent every way. */
	UStaticMesh* MakeTuft(int32 Blades, float Height, float Width, float Spread);
	UInstancedStaticMeshComponent* Plant(UStaticMesh* Mesh);

	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Ground;
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Night;
	UPROPERTY()
	TObjectPtr<UDirectionalLightComponent> MoonLight;
	UPROPERTY()
	TObjectPtr<USkyLightComponent> Sky;
	UPROPERTY()
	TObjectPtr<UExponentialHeightFogComponent> Mist;
	UPROPERTY()
	TObjectPtr<UPostProcessComponent> Eye;
	UPROPERTY()
	TObjectPtr<UMaterialInstanceDynamic> Grass;
	UPROPERTY()
	TObjectPtr<UMaterialInstanceDynamic> Heaven;
	UPROPERTY()
	TObjectPtr<UMaterialInstanceDynamic> Floor;
	FRandomStream Dice = FRandomStream(11);
	float Shown = -1;
};
