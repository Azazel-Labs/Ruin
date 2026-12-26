**Your engine can draw a page's controls in its own world.** Style a control `appearance: host(brass-lever)`, and an app
that claims `brass-lever` draws it as a mesh of its own, with its own renderer. The page keeps the rest: the control's
value, hover, press and focus, keys and gamepad, events, bindings and accessibility.

- `Document::claim_look` and `take_look_changes` say what to draw: each control's value from 0 to 1, its states and where
  it is, only when something changed. `custom_number` and `custom_color` read its custom properties part way through their
  transitions, for a material's glow.
- `Document::point_on` takes what your own ray hit, as a control and how far along it. `ControlTrack` turns a ray into that
  for a fader, a lever or dial, and a flat pad. `place_control` says where the control is seen, for the arrow keys, anchored
  boxes and screen readers.
- From C and C#: `ruin_document_claim_look`, `ruin_document_take_look_change`, `ruin_document_point_on` and the rest;
  `examples/c/looks.c` shows them.
- A look that no app claims is drawn as any other control, with a warning that names it.
