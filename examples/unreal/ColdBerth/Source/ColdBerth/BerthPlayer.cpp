#include "BerthPlayer.h"

#include "Engine/GameViewportClient.h"
#include "UnrealClient.h"

#include "BerthPilot.h"

void ABerthPlayer::BeginPlay()
{
	Super::BeginPlay();
	SetPointing(false);
}

bool ABerthPlayer::InputKey(const FInputKeyEventArgs& Args)
{
	const bool bTaken = Super::InputKey(Args);
	ABerthPilot* Pilot = Cast<ABerthPilot>(GetPawn());
	return (Pilot && Pilot->Key(Args.Key, Args.Event, Args.AmountDepressed)) || bTaken;
}

void ABerthPlayer::SetPointing(bool bOn)
{
	if (bOn)
	{
		int32 Width = 0, Height = 0;
		GetViewportSize(Width, Height);
		SetMouseLocation(Width / 2, Height / 2);
		FInputModeGameAndUI Mode;
		Mode.SetHideCursorDuringCapture(false);
		Mode.SetLockMouseToViewportBehavior(EMouseLockMode::LockAlways);
		SetInputMode(Mode);
	}
	else
	{
		SetInputMode(FInputModeGameOnly());
	}
	bShowMouseCursor = bOn;
}
