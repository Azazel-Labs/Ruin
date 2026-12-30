- Breaking: in the Unreal plugin, what a bool didn't explain is an enum. `URuinPanelComponent::PointerButton` and
  `KeyInput`, `URuinControlComponent::PointerButton`, `URuinPointerComponent::Press` and `URuinViewBase::KeyOrPadInput`
  take an `ERuinPress` (Down, Up or Held); `URuinControlComponent::PointerMove` takes an `ERuinAim`, and
  `URuinViewBase::SetImageTexture` an `ERuinAlpha`. In C++
  the old calls still compile, with a warning that says what to write. In a Blueprint, set the new pin of these nodes
  again, as the checkbox it was doesn't carry over.
- Breaking: in the Unreal plugin, `URuinViewBase::SetTextFields` returns an `ERuinChange` (Changed, Unchanged or Failed). A size
  less than 0, or an `Em` that isn't from 16 to 256, fails and changes nothing, where it was brought into range before.
- Breaking: in the Unreal kit of the C API, `FRuinPage::Key` and `FRuinPage::PointerButton` take `FRuinPage::EPress`,
  `FRuinPage::CommitField` takes `FRuinPage::ESubmit`, and `FRuinPage::SetGamepad` is `GamepadConnected` and
  `GamepadDisconnected`. The old calls still compile, with a warning.
- Breaking: in Unity, `RuinPanel.PointerButton` takes `RuinPress`, `RuinKeys.Name` the `EventModifiers` that are held,
  and `SetImageTexture` and `RuinTextures.Set` a `RuinAlpha`; `RuinTextures.Set` takes a `RuinFirstRow` too. The old calls
  still compile, with a warning, unless they name the argument `topRowFirst:` and leave out `transparent`: write
  `firstRow: RuinFirstRow.Top`.
- Breaking: in Godot, `set_image_texture` takes `RuinView.TRANSPARENT` or `RuinView.OPAQUE`, and in C# `RuinAlpha`. A
  `true` still works in GDScript, and in C# with a warning. `RuinPanel3D.press()` needs no argument, and `release()` lets
  go; `press(true)` and `press(false)` do what they did.

<!-- upgrade: about files uproject: this can't read Blueprints. Those that call a Ruin function with a bool may need its new pin set: `PointerButton`, `KeyInput`, `KeyOrPadInput`, `Press`, `PointerMove` and `SetImageTexture` -->
