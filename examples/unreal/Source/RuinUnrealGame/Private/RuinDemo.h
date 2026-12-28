// The demo: in every game world, a cube spins under a URuinView showing Pages/demo.html over the whole viewport.
// The page takes the pointer and keys where it has something; the game gets them everywhere else.
//
// -RuinSelftest on the command line runs the selftest once the page has drawn a few frames, logs its line
// ("RUIN SELFTEST: PASS ..." or "... FAIL ...") and requests exit with the result. Check the report: the editor
// executable can return zero even when the requested exit status is a failure.
// -RuinShot=<file.png> saves a screenshot of the viewport, the page over the scene, first (and quits after it
// when there's no selftest).

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "RuinDemo.generated.h"

class AActor;
class URuinView;

UCLASS()
class URuinDemo : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;
	virtual void Deinitialize() override;

protected:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;

private:
	UPROPERTY(Transient)
	TObjectPtr<URuinView> View;

	UPROPERTY(Transient)
	TObjectPtr<AActor> Cube;

	bool bSelftest = false;
	bool bCanvasPassed = true;
	bool bDirectPassed = true;
#if RUIN_INSPECTOR
	bool bInspectorShortcutPassed = true;
#endif
	FString Shot;
	int32 Frames = 0;
	double Spin = 0.0;
};
