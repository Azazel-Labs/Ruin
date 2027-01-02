`Document::wake_at`, and `ruin_document_wake_at` in C, have the page drawn at a time of your own, though nothing on it moves
before then: a front end's timers go by it, as those of `.rnx` files do. `Document::next_frame_at` says the soonest.
