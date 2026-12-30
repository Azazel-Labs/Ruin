// Makes the swarm's Niagara assets from text, so that the repository has code to read and change rather than only a
// graph: the module /Game/Fireflies/Swarm, whose Custom HLSL is Shaders/Swarm.hlsl, and the system NS_Fireflies that
// runs it. Scripts/make_look.py calls it.

#pragma once

#include "CoreMinimal.h"
#include "Kismet/BlueprintFunctionLibrary.h"
#include "SwarmMaker.generated.h"

class UMaterialInterface;
class UNiagaraScript;
class UNiagaraSystem;

UCLASS()
class USwarmMaker : public UBlueprintFunctionLibrary
{
	GENERATED_BODY()

public:
	/** Fills Module, a copy of Niagara's empty module, with the inputs, the code and the outputs. Returns what went wrong. */
	UFUNCTION(BlueprintCallable, Category = "Fireflies")
	static FString WriteModule(UNiagaraScript* Module, const FString& Code);

	/** Makes the system Name in Folder: one GPU emitter that runs Module, drawn as sprites with Material. */
	UFUNCTION(BlueprintCallable, Category = "Fireflies")
	static UNiagaraSystem* MakeSystem(const FString& Name, const FString& Folder, UNiagaraScript* Module, UMaterialInterface* Material, FString& OutProblems);
};
