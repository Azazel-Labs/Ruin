`Options` gains `gamepads`. Code that writes out every field needs it, or `..Options::default()`. An app that reads
gamepads itself in Ruin's window sets it to `Gamepads::Off`, or the page hears each press twice.

Building the `window` feature on Linux takes libudev's headers: `apt install libudev-dev` on Debian and Ubuntu,
`dnf install systemd-devel` on Fedora. `window-software` alone doesn't.
