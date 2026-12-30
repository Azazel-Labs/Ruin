**Remotes you swipe.** `Input::Swipe` takes a finger on a touch surface that isn't the screen, such as an Apple TV's
remote or a gamepad's touchpad. A swipe moves the focus as arrows do and goes on when it's flicked, scrolls, and winds a
slider, also round the edge like a knob. `Document::swipe_lean` lets what's focused lean toward the finger. In C it's
`ruin_document_swipe`, `ruin_document_swipe_end` and `ruin_document_swipe_lean`, and Lua, Python and C# have it too
([how](docs/input.md#remotes)).
