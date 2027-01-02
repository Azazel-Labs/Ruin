// A render core's frame as the render thread takes it: the backend's half of Ruin's contract that has nothing to do with
// Unreal's graphics API (the comments of `RuinCore` in ruin.h), which RuinRender does the rest of.

#pragma once

#include "CoreMinimal.h"

struct FRuinFrame;
struct RuinCore;

/**
 * Copies what Core says changed, and the passes to draw, into Frame, and tells the core that its writes are taken. Nothing
 * in Frame points into the core afterwards. GameKeys are the textures the game gave.
 */
void TakeRuinFrame(RuinCore* Core, const TSet<uint64>& GameKeys, FRuinFrame& Frame);

/** Whether the GPU reads every block format that Ruin can hand over as it is. */
bool ReadsRuinBlocks();
