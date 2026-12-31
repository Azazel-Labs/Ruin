# Anchor positioning

How Ruin places a positioned box against another box on the page, as CSS Anchor Positioning does: tooltips,
popovers and menus that sit beside what they belong to, and flip or move when that side runs out of room.
Components' own popups use `components::place_popup`; this is the same for pages written in CSS.

## What it supports

- `anchor-name: none | <dashed-ident>#` names a box an anchor; `anchor-scope: none | all | <dashed-ident>#` limits
  names to a subtree.
- `position-anchor: auto | none | normal | <dashed-ident>` is a positioned box's default anchor.
- `anchor(<dashed-ident>? <side>, <fallback>?)` in `top`, `right`, `bottom`, `left` and `inset`, also inside
  `calc()`: the position of an edge of the anchor (`top`, `left`, `start`, `end`, `self-start`, `center`, a
  percentage...), as a distance from that inset's edge of the containing block.
- `anchor-size(<dashed-ident>? <size>?, <fallback>?)` in sizes, insets and margins.
- `position-area`: one of the nine cells around the anchor, or spans of them, as the box's containing block,
  with the alignment that keeps it against the anchor; `anchor-center` in `justify-self` and `align-self`.
- `position-try-fallbacks`: `flip-block`, `flip-inline`, `flip-start`, `flip-x`, `flip-y`, `position-area` values and
  `@position-try` rules (insets, margins, sizes, self-alignment and `position-area`); `position-try-order`; `position-try`.
- `position-visibility: always | [anchors-valid || anchors-visible || no-overflow]`, `anchors-visible` when not
  set.

An inline element isn't an anchor yet: its text is in its block's lines, with no box to place another against. One with
a block in it has that block's place alone, without the text beside it. Make it an `inline-block`.

## Where it's done

An anchored box is out of flow, so nothing else's layout depends on where it goes. It's placed where every
positioned box is placed, in `ruin::flow`'s out-of-flow pass (`compute/oof.rs`), when its containing block has laid
out everything in it. An acceptable anchor is always inside that containing block (or is it), so by then the
anchor's box has its final size and place. No second layout pass.

- **Anchor rectangles.** `ruin::layout` finds the anchor's border box relative to the containing block
  (`Boxes::anchor_rect`): it walks up from the anchor's box, adding each box's place, to the containing block. Names
  are resolved once per layout, when boxes are built: each anchored box gets the box its name means for it (the last
  acceptable one in tree order).
- **Changes.** While a page has anchors, changed texts lay out through the boxes holding them instead of in place, and
  a box laid out alone that holds an anchor has its holders laid out again, so what's placed against it moves.
- **Areas.** The host gives `ruin::flow` the area a box goes in (`LayoutContainingBlock::placing_oof_box` returns an
  `AnchoredArea`): the cells' rectangle, narrowed about the anchor's center for `anchor-center` (and for `normal`
  across all three cells of an axis), with what `normal` aligns to there. The containing block it replaces stays the
  limit an overflowing box is kept inside. A right-to-left root makes the initial containing block right-to-left, as
  in browsers.
- **`anchor()` is a calc operation.** It's interned with the rest of a `calc()` program, so `calc(anchor(bottom)
  + 4px)` is one length. The out-of-flow pass tells the tree which box, which inset and which flips it's resolving
  for, and the tree's calc resolver evaluates the operation against that. An `anchor()` with no anchor and no
  fallback makes the property `auto`, as CSS says.
- **Fallbacks are tried in the pass.** Each option is the box's own insets, margins, sizes, alignment and area,
  flipped or replaced. The box is sized and placed for each in turn until one fits in its containing block, as
  browsers do; only the chosen one is laid out in full. `position-try-order` sorts them by the room each leaves.
  Each is settled when the box's style is converted: its `@position-try` rule's declarations over the box's own, then
  its tactics, which swap and mirror insets, margins, sizes, self-alignment, `position-area`'s cells and the anchor
  sides in `anchor()`. `ruin::flow` asks the host how many there are (`LayoutContainingBlock::oof_fallbacks`) and
  which to use (`use_oof_fallback`). A box centered on its anchor fits while it stays inside the area it was centered
  in.
- **Scrolling.** Layout places a box against its anchor as if nothing were scrolled. After each layout,
  `ruin::layout` lists the boxes with a default anchor (`Layouter::anchored`): the anchor it found, the boxes between
  the anchor and the box's containing block whose overflow isn't visible, and whether it overflowed wherever it
  was tried (`ruin::flow` tells the host, `LayoutContainingBlock::oof_fit`, for a box that's `no-overflow`). As
  those boxes scroll, the document moves the anchored box back by their scroll in a translate of its own
  (`Media::follow`), which paint draws as the host's translates are drawn, through the patch that rewrites a moved
  box's transform; scrolling lays nothing out. The same list decides `position-visibility` (`Media::hidden`): no
  anchor, an anchor outside the padding box of any of those boxes, or no fit hides the box, which then draws
  nothing and isn't hit; its `element_rect` and `drawn_rect` follow it.
- **The page's own scroll.** A host that lays a page out taller than its window and scrolls it (Ruin's window, the
  playground) says how far (`Document::set_page_scroll`), and the `position: fixed` boxes the viewport holds
  (`Layouter::pinned`) are moved by as much the same way, so they stay where they're seen. One anchored to what
  scrolls with the page scrolls with its anchor, and one the host places with `Document::set_translate` is on the page.
- **Cost.** A page with no anchors does nothing new: the styles' fields are empty and the pass's checks are one
  branch. An anchored box costs a walk up from its anchor and, when its first choice doesn't fit, a measure per
  option tried.
