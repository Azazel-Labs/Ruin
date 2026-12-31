// The meshes of every solid page, made once each: Ruin turns the outline into triangles, and Unreal makes a static mesh of
// them, both on worker threads. The game never waits for one.

#pragma once

#include "CoreMinimal.h"
#include "Engine/StaticMesh.h"
#include "RuinViewBase.h"
#include "Subsystems/WorldSubsystem.h"
#include "Tasks/Task.h"
#include "UObject/StrongObjectPtr.h"
#include "MagpieMeshes.generated.h"

/** What a mesh was made of, for the service switch to show. */
struct FMagpieSteps
{
	FRuinOutline Outline;
	FRuinSolid Solid;
	/** Each edge of the front's triangles, once. */
	TArray<TPair<int32, int32>> Front;
};

UCLASS()
class UMagpieMeshes : public UWorldSubsystem
{
	GENERATED_BODY()
public:
	/** The box of 1 by 1 by 1 that the material makes any rounded box of. Null until it's made. */
	UStaticMesh* Slab();
	/** The mesh under Key. Null until it's made: Make starts it. */
	UStaticMesh* Find(uint64 Key);
	const FMagpieSteps* StepsOf(uint64 Key) const;
	void Make(uint64 Key, const FRuinOutline& Outline, double Bevel);
	/** The same for the same outline and bevel, whatever page it's on. */
	static uint64 KeyOf(const FRuinOutline& Outline, double Bevel);
	virtual void Deinitialize() override;
	int32 Made = 0;

private:
	struct FMaking
	{
		uint64 Key = 0;
		TStrongObjectPtr<UStaticMesh> Mesh;
		TSharedPtr<FMagpieSteps> Steps;
		UE::Tasks::FTask Work;
	};
	void Take();
	void Start(uint64 Key, TSharedPtr<FMagpieSteps> Steps, TUniqueFunction<void(UStaticMesh*)> Fill);
	UPROPERTY() TMap<uint64, TObjectPtr<UStaticMesh>> Cut;
	TMap<uint64, TSharedPtr<FMagpieSteps>> Steps;
	TArray<FMaking> Making;
	uint64 Taken = 0;
};
