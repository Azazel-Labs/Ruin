// A maintenance drone that has decided the pilot is a fault. It hovers up, and throws sparks.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "BerthDrone.generated.h"

class UPointLightComponent;
class USphereComponent;
class UStaticMeshComponent;

UCLASS()
class ABerthDrone : public AActor
{
	GENERATED_BODY()

public:
	ABerthDrone();
	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;
	virtual float TakeDamage(float Damage, const FDamageEvent& Event, AController* By, AActor* Causer) override;

	bool IsAlive() const { return Health > 0; }
	/** Where to aim. */
	FVector GetHeart() const;

private:
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<USphereComponent> Body;
	UPROPERTY(VisibleAnywhere)
	TObjectPtr<UPointLightComponent> Eye;
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Lens;
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Ring;
	/** Its spark, on its way. */
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Spark;
	FVector SparkWay = FVector::ZeroVector;
	float SparkLeft = 0;

	FVector Velocity = FVector::ZeroVector;
	float Health = 60;
	float NextSpark = 1.6f;
	float Clock = 0;
	float Struck = 0;
};
