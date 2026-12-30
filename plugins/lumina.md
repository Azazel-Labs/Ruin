# Ruin {{version}} for Lumina

Pages written in HTML and CSS in the [Lumina](https://github.com/MrDrElliot/LuminaEngine) engine, drawn by its own
renderer. It's for the engine's source, as `Setup.bat` has set it up.

On Windows, double-click `setup.bat` and give it the engine's folder, the one with `LuminaBuild.bat` in it. It builds Ruin, which
takes 5 to 10 minutes the first time, and puts it in `Engine/Applications/RuinDemo`, with a demo that it says how to run.

## Your first page

In a game of your own, with C++ in its `Source` folder:

1. Copy the two files in `Engine/Applications/RuinDemo/FirstPage` to your game's `Source`: `first_page.html`, and `FirstPage.h` with
   the class whose values it shows and whose functions it calls.
2. Give your game's module Ruin, in its `.Build.cs`:

   ```csharp
   string Ruin = @"C:\path\to\LuminaEngine\Engine\Applications\RuinDemo";
   PrivateIncludePaths.Add(Ruin + @"\Source");
   PublicSystemIncludePaths.Add(Ruin + @"\Ruin\crates\ruin-capi\include");
   PublicAdditionalLibraries.Add(Ruin + @"\Ruin\target\release\ruin_capi.dll.lib");
   AddRuntimeDependency(Ruin + @"\Ruin\target\release\ruin_capi.dll");
   ```

3. Build your game and play. Press B, the button's own key, to buy a lamp. Then change the HTML while the game runs, and save it.

A page is opened with `Page.Open(this, "Source/hud.html")`, from any object with a world, and that's a HUD: the game keeps the mouse
and the keyboard, but for a button's own key. With `RuinLumina::ERuinPage::Menu` after the path it shows the cursor and has the input
until it closes.

If your page goes over the game, leave `html` and `body` without a background, as this one does: with one, even a see-through one,
the page keeps every click on the screen from the game. Give the background to the panels instead.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB: `--no-emoji` leaves it out. Ship the font's
license with your game: the setup puts it in the demo's folder, as `NotoColorEmoji-OFL.txt`.

[Ruin in Lumina](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/lumina/README.md) says how it's made.
