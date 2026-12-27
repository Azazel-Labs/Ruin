// Hands every key, mouse button and gamepad button to the pilot, in one place: no input assets.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/PlayerController.h"
#include "BerthPlayer.generated.h"

UCLASS()
class ABerthPlayer : public APlayerController
{
	GENERATED_BODY()

public:
	virtual void BeginPlay() override;
	virtual bool InputKey(const FInputKeyEventArgs& Args) override;
	/** Whether the cursor is free to move over a panel. */
	void SetPointing(bool bOn);
};
