#include "BerthLook.h"

#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "GameFramework/Actor.h"
#include "Materials/MaterialInterface.h"

UStaticMesh* Berth::Shape(const TCHAR* Name)
{
	return LoadObject<UStaticMesh>(nullptr, *FString::Printf(TEXT("/Engine/BasicShapes/%s.%s"), Name, Name));
}

UMaterialInterface* Berth::Look(const TCHAR* Name)
{
	return LoadObject<UMaterialInterface>(nullptr, *FString::Printf(TEXT("/Game/Berth/%s.%s"), Name, Name));
}

UStaticMeshComponent* Berth::Piece(AActor* On, const TCHAR* Shape, UMaterialInterface* Material, const FVector& At, const FVector& Size, const FRotator& Turn)
{
	UStaticMeshComponent* Made = NewObject<UStaticMeshComponent>(On);
	Made->SetMobility(EComponentMobility::Movable);
	Made->SetStaticMesh(Berth::Shape(Shape));
	Made->SetMaterial(0, Material);
	Made->SetCollisionProfileName(TEXT("BlockAll"));
	Made->SetupAttachment(On->GetRootComponent());
	Made->SetRelativeTransform(FTransform(Turn, At, Size / 100));
	Made->RegisterComponent();
	return Made;
}
