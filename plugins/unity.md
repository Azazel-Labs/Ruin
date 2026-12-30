# Ruin {{version}} for Unity

Pages written in HTML and CSS as your game's UI, drawn with Unity's own graphics. It's for Unity 2022.3 or newer.

1. Close Unity.
2. On Windows, double-click `setup.bat` and give it your project's folder, the one with `Assets` in it. On a Mac or
   Linux, run `./setup.sh path/to/YourGame`. It builds Ruin on your computer, which takes 5 to 10 minutes the first time.
3. Open the project, open the scene `Assets/FirstPage/FirstPage` and press Play.

That's your first page: `first_page.html`, and beside it the script whose fields it shows and whose methods it calls. Press its
button, and change the HTML while the game runs. To have it over your game, add the script `FirstPage` to any GameObject of your
scene. It fills the screen, and clicks go through to the game wherever it shows nothing.

If your page goes over the game, leave `html` and `body` without a background, as this one does: with one, even a see-through one,
the page keeps every click on the screen from the game. Give the background to the panels instead.

For a page of your own, write `Hud.html` with a script `Hud.cs` beside it, whose class inherits `RuinPage`, and add that to a
GameObject.

The package goes to `Packages/com.azazel-labs.ruin`, with a library for the system you ran the setup on. For the other
systems your game runs on, run it there too. The library has Ruin's inspector in it, which Ctrl+Shift+W opens in the editor and
in development builds: for the game you ship, run the setup with `--no-inspector`.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `--no-emoji` leaves it out. Ship the font's
license with your game: the setup puts it beside the library, as `NotoColorEmoji-OFL.txt`.

[Ruin in Unity](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/unity/README.md) says how to use it.
