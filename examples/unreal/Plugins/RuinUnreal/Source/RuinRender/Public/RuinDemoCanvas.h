// A GPU-only pattern renderer for this example and its CPU/GPU parity checks.
#pragma once
#include "RuinCanvas.h"

/** Zero accepts every canvas; otherwise only the given document-scoped generational node is handled. */
RUINRENDER_API TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> MakeRuinDemoCanvasRenderer(uint64 Node = 0);
