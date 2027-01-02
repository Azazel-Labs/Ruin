#pragma once

#include "CoreMinimal.h"

class UWorld;

/** Has Unreal's support for screen readers go through a page, with no reader on: what it would say, what its user does, and
 * where the focus goes. Empty when all's well, or what isn't. */
FString CheckRuinReader(UWorld* World);
