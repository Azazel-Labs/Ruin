A window opens in a debug build on Windows, where `ruin view` ended with "thread 'main' has overflowed its stack" on any
page. An app that opens one with `ruin::window` leaves far more of the main thread's stack free too.
