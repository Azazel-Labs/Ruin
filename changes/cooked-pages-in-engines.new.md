**Unreal and Unity parse your pages when they package your game.** Ruin's plugins do it by themselves, as Godot's does: the
game then opens a page without parsing its HTML and CSS, and the build's log says what's wrong with a page, with its file and
line. In Unreal it's the pages in the folders your project packages ("Additional Non-Asset Directories to Package"), in Unity
those of your `RuinPage` classes and in `StreamingAssets`. In the editor nothing changes, and a page that isn't the one that was
cooked is parsed.
