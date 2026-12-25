#pragma once

#include "CoreMinimal.h"

class UWorld;

/** Points at pages on panels in the world, presses their buttons with the pointer and a gamepad, and reads what their markup
 * shows. Empty when all's well, or what isn't. */
FString CheckRuinPanels(UWorld* World);
