- `Document::set_language("ar")` puts a page in the player's language, whatever its markup says: `lang` for quotation marks, line
  breaks, the shapes of letters and a screen reader's voice, and a layout from the right for Arabic, Hebrew and others that read
  that way. `""` gives the page its own back. It's `ruin_document_set_language` in C and `Document.SetLanguage` in C#.
