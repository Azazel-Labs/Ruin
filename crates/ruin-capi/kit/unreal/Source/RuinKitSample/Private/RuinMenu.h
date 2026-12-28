// The sample: in every game world, a menu for two players over the viewport, from markup and styles in the program, as a
// game hands Ruin what's in an archive of its own.
//
// -RuinSelftest checks the plugin with the package it was built with, writes a line for each check and a last one, "RUIN
// SELFTEST: PASS" or "FAIL", to the log and to the file that -RuinReport=<file> names (a Shipping game has no log), with
// pictures beside it of what's drawn wrong, and quits with 0 or 1. -RuinShot=<file.png> saves a picture of the menu on the screen, and quits.

#pragma once

#include "CoreMinimal.h"
#include "Subsystems/WorldSubsystem.h"
#include "RuinMenu.generated.h"

class FRuinPage;
class SRuinPage;

UCLASS()
class URuinMenu : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	/** The menu's page, from what FRuinPage::Cook gave for it if that's given, and null when it can't be had, which the log
	 * explains. */
	static TSharedPtr<FRuinPage> Open(TConstArrayView<uint8> Cooked = {});

	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;
	virtual void Deinitialize() override;

protected:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;

private:
	TSharedPtr<FRuinPage> Page;
	TSharedPtr<SRuinPage> Widget;
	bool bSelftest = false;
	FString Shot;
	int32 Frames = 0;
};

/**
 * The selftest's report, a line for each check: the last says whether all held. A frame that's drawn wrong is saved as the
 * GPU and the CPU drew it, in PNG files whose names start with Pictures, when that isn't empty.
 */
FString RunRuinKitSelftest(const FString& Pictures, bool& bOutPassed);
