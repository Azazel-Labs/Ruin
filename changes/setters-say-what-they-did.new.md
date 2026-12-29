**Every setter says what it did, the same way everywhere: changed, unchanged or failed.** In Rust it returns `Change`:
`doc.set_text(node, "3 left").changed()` says whether there's anything to do about it, and `Change::Failed(why)` says
why it didn't work. A setter's answer can be ignored without a warning. In C it's `RuinChange`, and `ruin_last_error`
has the reason.
