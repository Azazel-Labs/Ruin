**Pages can be parsed when your game is built, not when it runs.** Godot's extension does it by itself when you export a game:
opening a page then reads what it found instead of the page's HTML and CSS, and the export's log says what's wrong with a page,
with its file and line. In Rust, `ruin::page!("menu.html")` puts a page in the program that way, and `ruin cook` (or
`ruin::cook::folder` in a build script) does a folder of pages, for Bevy and apps of your own. In C and C# it's
`ruin_document_cook` and `Document.Cook`. A page looks the same either way, and while you make it nothing changes: a page or a
Ruin that's another than the one cooked is parsed.

Ruin's own style sheet is built in already parsed, so opening the first page costs less.
