// "Le' Firefly, behind the scenes" in Unreal's own editor: the menu simulated in the level viewport, its actor selected, and
// what the Details panel says of it. It films the editor's window, and isn't there otherwise:
//
//     UnrealEditor Fireflies.uproject -RenderOffscreen -EditorFilm=a/folder -MakingCues=cues.txt
//
// It ends without saving anything, the editor's layout included.

#pragma once

#include <atomic>

#include "CoreMinimal.h"
#include "EditorSubsystem.h"
#include "TickableEditorObject.h"
#include "EditorFilm.generated.h"

class AFireflyMenu;
class SWindow;
struct FKey;

UCLASS()
class UEditorFilm : public UEditorSubsystem, public FTickableEditorObject
{
	GENERATED_BODY()

public:
	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual void Initialize(FSubsystemCollectionBase& Collection) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;
	virtual ETickableTickType GetTickableTickType() const override { return HasAnyFlags(RF_ClassDefaultObject) ? ETickableTickType::Never : ETickableTickType::Always; }

private:
	bool Ready();
	void SetUp();
	void Play(AFireflyMenu& Menu);
	void Keep(int32 Frame);
	bool At(double When) const { return Before < When && Clock >= When; }

	FString Folder;
	TArray<float> Shots;
	TArray<float> Starts, Ends;
	float Total = 0;
	int32 Step = 0;
	int32 Waited = 0;
	double Clock = -13;
	double Before = -13;
	TWeakPtr<SWindow> Window;
	std::atomic<int32> Saving = 0;
};
