**A plugin for your engine, with a setup script.** Each release now has a download for Unreal, Unity, Godot, Bevy,
macroquad and Lumina. Unpack it, run `setup.bat` or `setup.sh`, and give it your game's folder: it installs Rust if you
need it, builds Ruin from source for your computer, and puts the plugin where the engine looks for it. For Unreal it takes
an engine you build yourself, too. Run the next release's to update.

The engine integrations in `examples/` take Ruin from crates.io, so a copy of one in a game or an engine of your own
builds without a checkout of Ruin around it. The Unreal plugin gets Ferreal from GitHub, with no checkout of that either.
