Recording frames in the inspector, and the perf overlay's costs, take much less time for a page that's drawn on the CPU
or on another thread: each count drew every letter on the page again, which took 111 ms a frame on the heaviest example
page. A host of its own counts them the same way with `PerfOverlay::count_costs`.
