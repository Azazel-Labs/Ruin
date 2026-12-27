# Ruin {{version}} for Unreal Engine

Pages written in HTML and CSS as your game's UI, drawn by Unreal's own renderer. It's for Unreal Engine 5.8.

1. Close Unreal.
2. On Windows, double-click `setup.bat` and give it the folder with your `.uproject` in it. On a Mac or Linux, run
   `./setup.sh path/to/YourGame`.
3. Build your editor as you always do. Unreal builds the plugin with it, and runs Cargo for its Rust part.

The plugin goes to `Plugins/RuinUnreal` in your project. If you build the engine itself from source, give the setup that
folder instead, and it goes to `Engine/Plugins/Runtime/RuinUnreal`, for every project to turn on. Unreal builds a
project's plugins only when the project has C++ in it: an empty class is enough.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB. Its license goes beside your game's program
as `NotoColorEmoji-OFL.txt`: ship it too. To leave the font out, take `emoji` out of the features in
`Source/RuinUnreal/RuinUnreal.Build.cs`.

Then make a `URuinView`, load a page into it and put it on the screen: [Ruin in
Unreal](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/unreal/README.md) says how, and has two sample
games.
