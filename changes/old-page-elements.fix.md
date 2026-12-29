- An element's number (a `NodeId`, or a `RuinNode` in C) that you got before a page was loaded again names nothing in the
  new page. It used to name whatever was in the same place there: with a heading added above two buttons, the old number
  of Quit was Play's, and `set_text` with it changed Play. Look elements up again after a reload, as before.
