- Breaking: in C, the functions that set something return `RuinChange`, not `RuinStatus` or `bool`:
  `RUIN_CHANGE_FAILED` is 0, `RUIN_CHANGED` 1 and `RUIN_UNCHANGED` 2. **Look for `== RUIN_OK` and `!= RUIN_OK` on a
  `ruin_..._set_...` call: C still compiles them, and they now mean the opposite**, as `RUIN_OK` is 0 too. Write `if
  (ruin_document_set_text(doc, node, text) == RUIN_CHANGE_FAILED)`, or `if (!ruin_document_set_text(…))`.
  `ruin_document_focus`, `ruin_document_scroll_to` and `ruin_document_select_option` return it as well. A `bool` that
  said "changed" is `== RUIN_CHANGED` now. `ruin_core_set_blocks` is `ruin_core_set_reads_blocks`.
- Breaking: in Rust, every public `set_...` method returns `Change`. They're in `Document`, `Scene`, `View3d`,
  `Renderer`, `Surface`, `RenderCore`, `AppFrame`, `Browser`, `VirtualList`, `DockLayout`, `PlayingWith`,
  `PerfOverlay`, `FrameRecorder`, `EventTrace`, `Reflector`, `PageInspector`, `InspectorPanel`, `InspectorInput`,
  `Device`, `Animation`, `TextEngine`, `Layouter`, `Tree`, the terminal's `Frame` and `Painter`, and `cast::Host`,
  with `set_flavor`. So do `Document::focus`, `Document::scroll_to`, `Document::select_option` and
  `VirtualList::scroll_to_item`. Where one returned `bool`, add `.changed()`. Where one returned a `Result`, add
  `.result()` for `?`, or match `Change::Failed(e)` in place of `Err(e)`; `unwrap` and `expect` are there too. Where a
  closure or a `match` arm ended in a setter that returned nothing, end it in `;`, or write `_ = doc.set_time(t)`.
- Breaking: `Document::set_animation` returns `Change<String>`, and `Document::animation_warnings` has the warnings
  that were in its `Ok`. `AppFrame::set_cursor_grab`, which returns the grab it got, is `AppFrame::grab_cursor`.
- Breaking: these are named as setters now: `PerfOverlay::show` is `set_shown`, `Reflector::record_frames` and
  `InspectorPanel::record_frames` are `set_recording`, `Model::accept_late_names` is `set_accepts_late_names`,
  `DockLayout::hide_tab_action` is `set_tab_action_hidden`, `RemoteInspector::outline_on_device` is
  `set_outlined_on_device`, and `RenderCore::set_blocks` is `set_reads_blocks`.

<!-- upgrade: with c-answers -->
<!-- upgrade: code name ruin_core_set_blocks is ruin_core_set_reads_blocks -->
