# Carousels and animation triggers: where this branch is

A note for picking this up on `claude/project-thread-9lgovz`, written on 2026-12-25. Take it out when the branch lands:
the guide, the design and the change notes say what stays true.

## The plan, in order

1. **Scroll buttons and markers** (built): `::scroll-button()`, `::scroll-marker`, `::scroll-marker-group`,
   `scroll-marker-group`, `:target-current`, `:target-before`, `:target-after`. First because they replace the most code.
2. **`scroll-target-group` and `scroll-initial-target`** (built): a menu of links that follows its page, and a scroll
   container that starts at an item.
3. **Animation triggers** (built): `timeline-trigger`, `animation-trigger` and `trigger-scope`.
4. **`event-trigger`** (next): `click()`, `pointerenter()` and the rest start animations from input. Chrome 159 doesn't
   have it yet, so there's nothing to compare with but the draft. For a game's menus it would be the most useful of all.
5. **`:snapped`** and scroll-state queries (later): style the item that's snapped to, rather than its marker.

## What works

- `examples/carousels.html` is a game's season page with tabs, a news carousel, a menu that follows its list, a strip of
  rewards that starts at the current one, and bars that fill as they come into view. It has no code. Try it with
  `cargo run -p ruin --features cli -- view examples/carousels.html`.
- Mouse, touch, Tab, arrow keys, Enter and a gamepad's d-pad work the buttons and markers. The test of what a Steam Deck's
  d-pad can reach passes on the sample.
- Screen readers get buttons, links or tabs, with names from `content: "" / "The name"`.
- Each step of the tests (`document/tests/carousel.rs`, `document/tests/triggers.rs`) is compared with a frame drawn from
  scratch, and what they expect was measured in Chrome 159 where Chrome has the feature.
- C, C# and Lua name the new pseudo-elements in events (`RUIN_PSEUDO_SCROLL_MARKER` and the others).

## Choices that are easy to change

- **Focus stays on a marker that's pressed.** Browsers put Tab's next stop inside the element it leads to. With a gamepad
  it's better to go on to the next marker. (`Document::activate_scroll_part`)
- **A button that runs out of room keeps the focus** while it's `:disabled`, so pressing on doesn't lose the place.
- **A button scrolls 87.5% of the view,** as Page Down does. A smooth scroll counts as being where it's going.
- **Nothing on the page's own scrolling:** the host scrolls the page, so `html` gets no buttons or markers. A `view()`
  trigger there counts as in view, so what waits to appear shows rather than staying hidden for good.
- **`scroll-initial-target` moves the nearest scroll container only,** as Chrome does, and stays put until it's scrolled.
- **`overflow: hidden` gets no buttons or markers,** as it isn't a scroll container in Ruin. In a browser it is one, and
  carousels there often use it. Write `overflow: auto; scrollbar-width: none`. It does nothing without saying so today: a
  diagnostic would be better, and so would making it a scroll container.
- **An animation whose trigger is taken away stays as it was.** So does one that's `paused` when its trigger fires.

## Not built

- `::scroll-button(prev)` and `(next)`, `::column::scroll-marker`, pseudo-elements inside a button or a marker, counters
  in a button's `content`, more than one timeline for a trigger, and `timeline-trigger-range`. Each is a diagnostic or
  listed in design.md's Status.
- Parts have no implicit anchor. Give the scroll container an `anchor-name` and the button a `position-anchor`.

## Untested

- A real gamepad, a real touchscreen and a real screen reader: the tests send their events, and nobody has held one.
- The whole GPU comparison suite: only the smoke test was drawn on a (software) GPU here. No drawing code changed.
- macOS and Windows, and how fast it is. A page with no carousel or trigger should cost one empty check an update.
- Hundreds of markers in one group, and virtual lists with markers.

## Found on the way, not fixed

- An absolutely positioned box, anchored to something inside a scroll container that isn't positioned and that it's
  inside of itself, doesn't follow as that scrolls. `position: relative` on the scroll container gets around it.

