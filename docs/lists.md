# Native lists: implementation under validation

This checkout adds list-item display types, generated ::marker boxes, list-style-type, list-style-position,
list-style-image, the list-style shorthand, and the implicit list-item counter. This work is not release-ready:
the integration gates listed below remain, and its Glyphux dependency is local and unpublished.

List numbering uses the same scoped counter program as counter()/counters(). HTML ol start/reversed,
li value and ol/ul/li type map to presentational hints below author rules. Numeric, alphabetic, Roman,
bullet, literal-string and anonymous symbols() markers share the counter representations. All five string
systems use the same formatter as counter()/counters(); see [counter styles](counters.md). Explicit list-item
increments override the implicit increment; counter-increment:none and hiding only the marker do not stop numbering.

Inside markers precede ::before in the inline contents. Outside markers have independently shaped leaves,
anchored outside the principal padding box and aligned to the first content baseline. Their suffix spaces
participate in marker width. RTL markers take the bidi shaping path. Empty items establish a principal line
strut. Marker nodes are separate from authored children, so selectors and document edits do not count them.

The native Chrome oracle records marker text, principal boxes and outside marker boxes using Ahem.
Numbering, twelve live mutations, principal and outside-marker geometry, and retained list insertion pass.
The mixed-font line-height failure is fixed with per-run line-box metrics and an independent containing-block
strut. The large inside marker now produces the same 33px line as Chrome. Cache keys, retained layout and
text worker jobs carry these metrics; the direct ASCII path emits at the correct baseline in one pass.
The complete document suite passes, and browser conformance remains 6490/6800 with no regressions.
Outside-marker hit testing targets the list item and follows ancestor clipping, visibility, pointer-events
and transforms. Empty list items retain their strut after viewport-dependent dimensions change. Serial and
four-worker list updates agree; C markup mutations match fresh CPU renders. Incremental GPU list frames
match CPU and fresh GPU frames at 1x, 1.5x and 2x. See [the native list example](../examples/lists.html).

URL and gradient image markers now use ordinary inline object sizing and the existing CPU/GPU image
painter. Loaded URLs take their natural size (including sprite regions); missing URLs use list-style-type.
Explicit marker content overrides images. Gradients default to a 1em square. The image is followed by
U+0020, included in outside marker width and RTL placement. Shorthand parsing resets all three longhands,
including disambiguation of none; CSS-wide keywords reset/inherit all three. Relative gradient lengths
compute where declared and survive inheritance; viewport changes recompute them.

Loading, replacing, resizing and removing images use normal generated-content invalidation. Same-size
pixel replacements repaint, and image/text switches rebuild the relevant inline contents. The ordinary
resource loader discovers list image URLs in stylesheets and inline styles. Serial/worker live frames and
C markup edits match fresh frames. URL/gradient GPU frames match CPU and fresh GPU frames at 1x/1.5x/2x.

Image marker browser differences are explicit: Chrome 158 uses a smaller default gradient and a fixed
image gap instead of the draft's image-plus-space model. Tall outside markers do not increase Sprig's
principal line height; Chrome expands it. That outside height interaction is undefined in the draft.
See [the image oracle and exact geometry](../crates/sprig-document/src/tests/data/list-images-browser.md).
Inside image markers participate in ordinary line height. No special rasterization path is introduced.

Markers retain animation/transition timing, important priority and explicit text-inheritance boundaries.
The supported text paint families animate on both inside and outside markers: color, text-shadow, text fill,
text stroke color and discrete text stroke width. Box-only animation properties (opacity, transform,
backgrounds, borders, box shadows and filters) do not apply to the marker. Pause/resume preserves its clock;
number changes preserve its generated identity; removing it cancels its animation. Rust and C animation
events name the originating list item and ::marker. Layout/font/content animation remains outside Sprig's
current animation subset, as on ordinary elements. Tests compare sampled animated pixels to independent
static values, check explicit markers under animated ancestors, and cover CPU/GPU retained-frame parity.

Generated ::before and ::after boxes with display:list-item now have their own markers. Select them with
::before::marker or ::after::marker; ::marker alone selects only markers of authored elements. They inherit
from their generated parent, while attr() reads the authored origin. Numbering and quotation tokens share
the sparse context program, including reversed discovery and containment. Nested marker resource edits,
removal, hit testing and animation use the normal generated-node paths. Rust animation events identify
BeforeMarker/AfterMarker; C exposes SPRIG_PSEUDO_BEFORE_MARKER and SPRIG_PSEUDO_AFTER_MARKER.
Geometry matches the captured Chrome fixture. Counter values follow the draft's tree-order increments;
Chrome 158 gives different values for generated list items and their nested markers. See the
[nested marker oracle](../crates/sprig-document/src/tests/data/nested-lists-browser.md).

Further list integration still needs completion and verification before merging. The
local compatibility inventory records the implemented subset and differences. Mixed-size text intersecting
float bands now uses the candidate line's complete metrics. Inline objects receive the same float exclusions
for measurement, placement and baselines; live edits match fresh documents. Seven captured browser cases
cover mixed fonts, short line heights, vertical alignment and inline blocks on both float sides; see the
[float metrics oracle](../crates/sprig-document/src/tests/data/float-metrics-browser.md).
The preserved whitespace changes are integrated in this worktree: runs carry both space policy and
line metrics through worker layout, intrinsic measurement and cache identity. Main remains untouched.
A reproducible published Glyphux dependency remains the release gate; the current path override is local test scaffolding.
The required local Glyphux revision is 829cef9 on fix/paragraph-line-metrics, based on unpublished 0.14.0.
Named @counter-style rules now share the formatter, including additive/extends systems and fallback chains.
Padding, speech descriptors, image symbols and newer draft/ready-made predefined systems remain open.
No claim of complete CSS Lists support is made.

Standards: [CSS Lists](https://www.w3.org/TR/css-lists-3/) and
[HTML list rendering](https://html.spec.whatwg.org/multipage/rendering.html#lists).
