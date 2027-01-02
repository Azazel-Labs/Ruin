# Ruin {{version}} for Godot

Pages written in HTML and CSS as your game's UI, drawn with Godot's own renderer. It's for Godot 4.4 or newer.

1. Close Godot.
2. On Windows, double-click `setup.bat` and give it the folder with your `project.godot` in it. On a Mac or Linux, run
   `./setup.sh path/to/YourGame`. It builds Ruin on your computer, which takes 5 to 10 minutes the first time.
3. Open the project, open `first_page/first_page.tscn` and press F6. In a C# project, build it once first (the hammer at the
   top right), and the scene is `FirstPage.tscn`.

That's your first page: `first_page.html`, and beside it the script whose variables it shows and whose functions it calls.
Press its button, and change the HTML while the game runs. To have it over your game, drag the scene into yours. It fills the
screen, and clicks go through to the game wherever it shows nothing.

If your page goes over the game, leave `html` and `body` without a background, as this one does: with one, even a see-through one,
the page keeps every click on the screen from the game. Give the background to the panels instead.

For a page of your own, write `hud.html`, with a script `hud.gd` beside it that extends `RuinView` (in C#, `Hud.cs` with a class
that inherits `RuinPage`), and add that to your scene.

The extension goes to `addons/ruin`, with a library for the system you ran the setup on. For the other systems your game
runs on, run it there too: each adds its library to `addons/ruin/bin`. The library has Ruin's inspector in it, which
Ctrl+Shift+W opens in a game run from the editor or a debug export. For the game you ship, run the setup with
`--no-inspector`.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `--no-emoji` leaves it out. Ship the font's
license with your game: the setup puts it in `addons/ruin`, as `NotoColorEmoji-OFL.txt`.

[Ruin in Godot](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/godot/README.md) says how to use it.
