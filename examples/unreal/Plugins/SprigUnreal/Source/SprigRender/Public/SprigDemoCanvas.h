// A GPU-only pattern renderer for this example and its CPU/GPU parity checks.
#pragma once
#include "SprigCanvas.h"

/** Zero accepts every canvas; otherwise only the given document-scoped generational node is handled. */
SPRIGRENDER_API TSharedPtr<const ISprigCanvasRenderer, ESPMode::ThreadSafe> MakeSprigDemoCanvasRenderer(uint64 Node = 0);
