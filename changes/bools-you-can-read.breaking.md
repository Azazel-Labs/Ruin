- Breaking: in Rust, these take an enum where they took a bool. `Document::focus_next` takes `Toward::Next` or
  `Toward::Previous` (`true` was back); `Document::commit_text` takes `Submit`; `Document::register_property` takes
  `Inherits`; `Document::open_keyboard` takes `KeyboardFocus`; `Ui::option` and `Ui::tool` take `Selected`, and
  `Ui::tree_item` takes `Selected` and `TreeNode`; `Fx::polyline`, `Fx::polyline_widths` and `PathBuilder::polyline`
  take `Polyline`, as do `Polylines::push_run` and `Polylines::end`; `PathBuilder::arc_to` takes `ArcSize` and
  `ArcTurn`; `Image::from_blocks` takes `Alpha`; `write_hex` takes `Hex`; `TextEngine::choose` takes `FontStyle`;
  `Playback::frame`, `Playback::moving`, `Playback::from_now` and `Animation::frame_at` take `Repeat`, and a playing
  Lottie's `Playing::looping` is `Playing::repeat`: compare it with `Repeat::Loop`; `Viewer::pick` takes `PickBy`;
  `PerfOverlay::sync`, `FrameRecorder::record` and `FrameReport::of` take `CostSource`;
  `PerfOverlay::step_rebuilt`, `FrameRecorder::step_rebuilt`, `Reflector::next_section` and
  `InspectorPanel::next_section` take `Toward` (`true` was forward); `InspectorPanel::sync` takes `PageUpdate`.
- Breaking: `Modifiers::new(shift, ctrl, alt, meta)` is gone. Write `Modifiers::SHIFT | Modifiers::CTRL`, or
  `Modifiers::NONE.with_shift(shift)`. `Document::key_down`, `menu::key`, `select_click` and `DragSpec::scrub` take
  the `Modifiers` that are held, in place of a bool for each.
- Breaking: `PageFrame::new`, for the inspector and for a remote one, takes the scale alone; a frame is a changed one
  until `.with_changed(false)`.
- Breaking: `Picture::from_list` leaves out `uniform`; set the picture's own field where you passed `true`.
- Breaking: `TextInputHints::default_autocorrect` takes the mode alone: a password's field is never corrected.
- Breaking: what draws for Ruin takes enums too: `DrawnIn` in `placement_of`, `projection_layers` and `Scene::drawn`;
  `MaskBy` in `mask_value`, which leaves an inverted mask to its caller; `EmojiAt` in `emoji_at`; `ImageFilter` in
  `level_sampling`; `FilterPart` in `filter_geometry_track`; `Ray` in `winding`; and `edge_crossing` takes
  `Some(control point)` for a curve and `None` for a line.
- Breaking: in C, `ruin_document_key` and `ruin_document_pad_button` take `RUIN_PRESS_DOWN`, `RUIN_PRESS_HELD` or
  `RUIN_PRESS_UP`; `ruin_document_add_font` and `ruin_browser_add_font` take a `RuinFontStyle`;
  `ruin_document_commit_text` a `RuinSubmit`; `ruin_document_register_property` a `RuinInherits`;
  `ruin_document_set_screen_kind` a `RuinScreenShape`; `ruin_document_record_frame` a `RuinFrameKind`;
  `ruin_ui_option`, `ruin_ui_tool` and `ruin_ui_tree_item` a `RuinSelected`, and the last a `RuinTreeNode` too;
  `ruin_fx_polyline` and `ruin_view3d_polyline` a `RuinPolyline`. Each has 0 and 1 for what `false` and `true` were,
  so a bool you still pass does what it did. `ruin_document_key` has one press for what were `down` and `repeat`.
  `ruin_document_claim_look(doc, name, false)` is `ruin_document_release_look(doc, name)`, and
  `ruin_document_open_inspector` is `ruin_document_show_inspector`.

<!-- upgrade: code name ruin_document_open_inspector is ruin_document_show_inspector -->
