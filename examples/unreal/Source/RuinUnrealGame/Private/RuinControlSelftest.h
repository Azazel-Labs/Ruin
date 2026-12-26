#pragma once

#include "CoreMinimal.h"

class UWorld;

/** Works a page's controls that the game draws in the world, a lever, a button and a gauge, with the pointer and a gamepad, and
 * looks at the meshes, materials, bone and sequence that follow them. Empty when all's well, or what isn't. */
FString CheckRuinControls(UWorld* World);
