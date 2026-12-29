- `ruin check --access` names what flashes more than three times a second, which can bring on a seizure. An app has it as
  `Document::flash_lints`.
- `ruin check --text-size 2` names text that stays small, is cut off or covers other text once a player's text size is
  twice the usual, and `ruin view`, `render` and the others show the page so. An app has it as `Document::text_size_lints`.
- `ruin view --color-vision deuteranopia` shows a page as someone who is color blind sees it, and so does `ruin render`.
  Also `protanopia`, `tritanopia` and `achromatopsia`; for pixels of your own there's `ruin::paint::vision::ColorVision`.
