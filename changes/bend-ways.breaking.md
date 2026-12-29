Breaking: a bend is a `ruin::render::Bend` (`Bend::Y(40.0)`, `Bend::X` or `Bend::Dome`) and no longer a number of degrees.
`Document::curve` is `Document::host_bend`, and the `curve` of `WorldView`, `WorldPanel` and Bevy's `RuinPanel` is `bend`:
write `view.bend = doc.host_bend().unwrap_or_default()`. `Decl::HostBend`, `AnimatedValue::HostBend` and the `host_bend` of
`ComputedStyle` and `AnimatedValues` hold one too. In C, `ruin_document_curve` also says which way, and `RuinWorldView`
and `RuinWorldPanel` gain `bend`, after `curve`: 0, `RUIN_BEND_Y`, is what they did before. `RUIN_ABI_VERSION` is 26.

<!-- upgrade: none, a compiler finds it -->
