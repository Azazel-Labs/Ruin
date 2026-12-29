**Players who can't press quickly, steadily or with more than one switch can play.** `Document::set_input_times` sets how long
each player's input waits: a gamepad's repeats, a finger's hold and a double click, and three that are new. A shaking hand's
second press is ignored, a pointer presses what it rests on, and for one switch the focus goes from control to control by
itself. `Document::set_pad_button` has a gamepad's button do another's job on the page. C has
`ruin_document_set_input_time` and `ruin_document_set_pad_button`, C# `SetInputTime` and `SetPadButton`, and so do the Unreal
and Godot views ([how](https://github.com/Azazel-Labs/Ruin/blob/main/docs/input.md#input-that-waits-for-the-player)).
