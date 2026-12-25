**Screen readers follow the caret in a text field.** In Ruin's window and in Bevy, a reader says each letter, word and line as the
arrow keys move through a field, and what Shift selects. It can move the caret too. A host of your own has the text by
lines and characters in `AccessNode::text`, and moves the caret with `AccessAction::Select`.
