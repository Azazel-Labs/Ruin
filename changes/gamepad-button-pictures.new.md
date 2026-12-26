**Pictures of the buttons in the player's hands.** `<img src="pad:south">` is A on an Xbox controller or a Steam Deck,
Cross on a PlayStation's, B on a Switch's and Enter on a keyboard, and changes as the player picks up another. It works
the same in Bevy, Godot, Unity, Unreal, the web and C
([docs/input.md](https://github.com/Azazel-Labs/Ruin/blob/main/docs/input.md#pictures-of-the-buttons)).

- Blank buttons to fill in: `pad:blank/button?label=P1`, in seven shapes, and `pad:mouse/4` for a mouse's extra buttons.
- `doc.set_image("pad:playstation/south", image)` shows a picture of your own in place of Ruin's, such as a console
  maker's.
- `ruin render`, `check` and the others take `--pad xbox` (or `playstation`, `switch`, `steam-deck`, `generic`), to see a
  page as that player does.
- The C API has `ruin_pad_identify`, `ruin_document_set_pad`, `ruin_document_playing_with` and
  `ruin_document_set_playing_with`.
