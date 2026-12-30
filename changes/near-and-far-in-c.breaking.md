Breaking: in C and C#, `near` in `RuinCamera` and `RuinWorldView` is `near_plane`, and `far` in `RuinVoxelHit3d` is `distance`.
Windows' headers define `near` and `far` as nothing, so a program that included `windows.h` before `ruin.h` didn't compile, or, in C
with MinGW's gcc, went on with structs that were too small. Rust's names are as before.

<!-- upgrade: none, a compiler finds it -->
