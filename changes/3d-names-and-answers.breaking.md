- Breaking: every call that changes a 3D view has `3d` in its name. `Document::set_camera` is `set_camera3d`, `fit_camera` is
  `fit_camera3d`, `camera_fit` is `camera_fit3d`, `unfit_camera` is `unfit_camera3d`, and `rank_pin` is `rank_pin3d`.
- Breaking: 3D setters that answered with a bool, or nothing, say `Change`: `Document::fit_camera3d`, `unfit_camera3d`,
  `draw3d`, `remove_view3d`, `pin3d`, `pin3d_to`, `rank_pin3d`, `unpin3d`, `load_scene3d` and `remove_scene3d`, and
  `Scene::use_material`. Write `.changed()` where you used the bool, and `.failed()` for a node that can't be a view.
- Breaking: the same in C, where these return a `RuinChange`: `ruin_view3d_fit`, `ruin_view3d_fit_points`, `ruin_view3d_end`,
  `ruin_view3d_remove`, `ruin_view3d_pin`, `ruin_view3d_rank_pin`, `ruin_view3d_unrank_pin`, `ruin_view3d_unpin`,
  `ruin_scene_use_material`, `ruin_scene_pin`, `ruin_scene_clear` and `ruin_gizmos_end`. **Look for `== RUIN_OK` on each**: it
  still compiles, and now means that the call failed. Write `!= RUIN_CHANGE_FAILED`. `ruin_view3d_end` and
  `ruin_gizmos_end` no longer take `out_changed`: they return `RUIN_CHANGED` or `RUIN_UNCHANGED`.

<!-- upgrade: with c-answers -->
