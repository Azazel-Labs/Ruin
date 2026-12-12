# Inspecting a Sprig page

Development samples open the separate inspector document with **Ctrl+Shift+W**. Pick selects a page element;
Escape closes the inspector. The tree, current attributes/computed properties, original markup locations,
diagnostics and bounded event history are described in [the design](design.md#inspector-and-standards-completion).

## Explaining the base cascade

Open **Cascade** after selecting an element. It stays inactive while collapsed. The view shows matched,
expanded longhands, including the typed value produced after `var()` substitution. Each declaration says:

- **Selected:** the last surviving declaration for that longhand in this element's base cascade.
- **Overridden:** another surviving declaration replaces it.
- **Rollback resolution:** the shared `revert`/`revert-layer` pass removed it. This includes rollback directives
  and declarations eliminated while choosing the lower-origin/layer value, not just overridden declarations.

Rows include origin, importance, the most specific matching selector's `(IDs, classes, types)` tuple, named or
anonymous layer path, original stylesheet location and a bounded rule/declaration excerpt. Inline styles and
SVG/HTML presentation hints show current parsed values. They deliberately do not claim that an old markup
offset still points at a runtime-edited attribute.

**Show ancestors** includes ancestors' own cascades, so inherited values and custom properties can be followed.
Not every property in that view inherits. **Show defaults** includes user-agent declarations. Neither view
invents a declaration for an initial or implicitly inherited value. Pseudo-element inspection uses the authored
owner's cascade, including `::before::marker` and `::after::marker`.

The view refreshes with inspected-page changes and selection, or with **Refresh cascade**. Explicit refresh also
works after a change that produced no rendering damage, and can inspect pending edits before the page updates.
The visible list is limited to 200 declarations and bounded excerpts; the report API returns every record.

## Report API and shipping builds

Enable `sprig-ui`'s `inspect` feature for `Document::inspect_cascade(node, viewport)`. It works without a window,
GPU, widgets or event tracing. `reflector` enables it automatically. Use the live frame's viewport to compare
its styles, or supply a viewport to inspect a page before its first update.

The report owns the selected base style, ancestor/pseudo declaration records and replay diagnostics. Source IDs
and node IDs belong to the inspected document. The replay clones its atom table, builds a matching rule index
for the requested media environment, and styles only the required ancestor path using the same matcher,
variable resolver, priority and rollback passes as rendering. It does not update layout, paint, input state,
event logs, sources or the live style store. It retains no history on ordinary styled elements.

Omit `inspect` and `reflector` to exclude the replay API and tracing fields. Features are additive: inspect the
complete application's dependency graph. CI checks shipping CLI, C and Godot graphs for both document/style
inspection and event tracing, in addition to excluding the reflector.

## Limits

This explains the base declaration cascade. Animations, transitions, runtime paint overrides and layout's used
values are separate; the report's style can differ from a live animated frame. Marker property restrictions
and other post-cascade adjustments still apply after declaration selection. Invalid parsed declarations are
diagnostics, not matched rows; variables invalid at computed-value time appear as the actual `unset` fallback.

Per-property inheritance links, animation/keyframe provenance, runtime widget call sites, clickable source
navigation and a remote debugger remain future work. No C report ABI is added: C, Godot, Unreal and Lumina hosts
get the shared Cascade panel through their existing optional inspector overlay.
