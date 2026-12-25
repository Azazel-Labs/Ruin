- `ruin:native` looks like macOS 26 on a Mac, GNOME on Linux, and KDE's Breeze in Plasma, light and dark.
- Ruin's window follows the accent color, Reduce Motion and Increase Contrast on a Mac, and the accent color, light or dark, text size, contrast and animation setting on Linux. That takes `zbus` there: about 50 more crates to build, and 1 MB more in a program without the feature `access`, which has it already.
- `Platform::here()` tells which system and Linux desktop a page is on, `Platform::Kde` is new, and `--platform kde` tries it anywhere.
- With `ruin:native` on Windows and the Mac, a drop-down's menu opens with the chosen option where the field shows it.

<!-- allow: command dependencies -->
