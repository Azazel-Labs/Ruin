#pragma once

#include "CoreMinimal.h"

/** Several pages over the game: which of them, or what's behind them, has a click and a key. It's called each frame, as Slate has
 * to draw between two steps, until it returns true. `Wrong` then says what failed, and is empty when nothing did. */
bool CheckRuinPages(UWorld* World, FString& Wrong);
