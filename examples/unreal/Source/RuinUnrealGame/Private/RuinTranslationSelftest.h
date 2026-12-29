#pragma once

#include "CoreMinimal.h"

/**
 * Checks that Pages/translated.html is in the player's language as they change it, with the translations that
 * localization_test.py makes. Returns what went wrong, or nothing.
 */
FString CheckRuinTranslation();
