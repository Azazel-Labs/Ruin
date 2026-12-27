# Ruin {{version}} for Godot

Pages written in HTML and CSS as your game's UI, drawn with Godot's own renderer. It's for Godot 4.4 or newer.

1. Close Godot.
2. On Windows, double-click `setup.bat` and give it the folder with your `project.godot` in it. On a Mac or Linux, run
   `./setup.sh path/to/YourGame`.
3. Open the project, and add a `RuinView` node, or a `RuinPage` in C#.

The extension goes to `addons/ruin`, with a library for the system you ran the setup on. For the other systems your game
runs on, run it there too: each adds its library to `addons/ruin/bin`. With `--inspector` the library has Ruin's
inspector in it (Ctrl+Shift+W), which is for you and not for the game you ship.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `--no-emoji` leaves it out. Ship the font's
license with your game: the setup puts it in `addons/ruin`, as `NotoColorEmoji-OFL.txt`.

[Ruin in Godot](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/godot/README.md) says how to use it.
