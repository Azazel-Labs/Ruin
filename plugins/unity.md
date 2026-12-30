# Ruin {{version}} for Unity

Pages written in HTML and CSS as your game's UI, drawn with Unity's own graphics. It's for Unity 2022.3 or newer.

1. Close Unity.
2. On Windows, double-click `setup.bat` and give it your project's folder, the one with `Assets` in it. On a Mac or
   Linux, run `./setup.sh path/to/YourGame`.
3. Open the project, and add a Ruin Overlay to a GameObject. Its page is a file under `Assets/StreamingAssets`.

The package goes to `Packages/com.azazel-labs.ruin`, with a library for the system you ran the setup on. For the other
systems your game runs on, run it there too. The library has Ruin's inspector in it, which opens in the editor and in
development builds: for the game you ship, run the setup with `--no-inspector`.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `--no-emoji` leaves it out. Ship the font's
license with your game: the setup puts it beside the library, as `NotoColorEmoji-OFL.txt`.

[Ruin in Unity](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/unity/README.md) says how to use it.
