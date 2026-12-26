**The inspector works in every engine.** Ctrl+Shift+W opens it over a game's page in Unity, Bevy and macroquad too, and in
Godot and Unreal it now records what frames cost and captures what one draws, as it does in Ruin's own window. A game
can open it from a debug menu: `RuinPage::show_inspector` in Bevy and macroquad, `RuinOverlay.InspectorShown` in Unity,
`RuinView.show_inspector` in Godot, `ruin_document_open_inspector` in C.
[How to turn it on in each](docs/inspector.md#in-a-game-engine).

An engine of your own connects it with one type, `ruin::reflector::PageInspector`.
