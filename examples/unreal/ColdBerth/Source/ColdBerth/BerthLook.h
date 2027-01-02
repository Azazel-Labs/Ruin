// What the ship is made of: Unreal's basic shapes, in materials Scripts/make_look.py makes.

#pragma once

#include "CoreMinimal.h"

class AActor;
class UMaterialInterface;
class UStaticMesh;
class UStaticMeshComponent;

namespace Berth
{
	/** Cube, Cylinder, Cone or Sphere: a metre each way. */
	UStaticMesh* Shape(const TCHAR* Name);

	UMaterialInterface* Look(const TCHAR* Name);
	inline UMaterialInterface* Hull() { return Look(TEXT("MI_Hull")); }
	inline UMaterialInterface* Trim() { return Look(TEXT("MI_Trim")); }
	inline UMaterialInterface* Floor() { return Look(TEXT("MI_Floor")); }
	inline UMaterialInterface* Hazard() { return Look(TEXT("MI_Hazard")); }
	inline UMaterialInterface* Light() { return Look(TEXT("MI_LightCold")); }
	inline UMaterialInterface* LightWarm() { return Look(TEXT("MI_LightWarm")); }
	inline UMaterialInterface* LightRed() { return Look(TEXT("MI_LightRed")); }
	/** See-through and lit from its edges: a good's model at the kiosk. */
	inline UMaterialInterface* Ghost() { return Look(TEXT("M_Ghost")); }

	/** Puts a piece on an actor, in cm from its root. */
	UStaticMeshComponent* Piece(AActor* On, const TCHAR* Shape, UMaterialInterface* Material, const FVector& At, const FVector& Size,
		const FRotator& Turn = FRotator::ZeroRotator);
	inline UStaticMeshComponent* Box(AActor* On, UMaterialInterface* Material, const FVector& At, const FVector& Size,
		const FRotator& Turn = FRotator::ZeroRotator)
	{
		return Piece(On, TEXT("Cube"), Material, At, Size, Turn);
	}
}
