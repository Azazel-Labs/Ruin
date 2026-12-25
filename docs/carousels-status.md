# Carousels and animation triggers: where this branch is

A note for picking this up on `claude/project-thread-9lgovz`, written on 2026-12-25. Take it out when the branch lands:
the guide, the design and the change notes say what stays true.

## The plan, in order

1. **Scroll buttons and markers** (built): `::scroll-button()`, `::scroll-marker`, `::scroll-marker-group`,
   `scroll-marker-group`, `:target-current`, `:target-before`, `:target-after`. First because they replace the most code.
2. **`scroll-target-group` and `scroll-initial-target`** (built): a menu of links that follows its page, and a scroll
   container that starts at an item.
3. **Animation triggers** (built): `timeline-trigger`, `animation-trigger` and `trigger-scope`.
4. **`event-trigger`** (being tried on a branch of its own): `click()`, `pointerenter()` and the rest start animations from input. Chrome 159 doesn't
   have it yet, so there's nothing to compare with but the draft. For a game's menus it would be the most useful of all.
5. **`@container scroll-state()`** (built): style the item that's snapped to, an edge there's more past, and a header by which way
   its box was last scrolled. `:snapped` is an older draft's name for the same, which no browser has.

## What works

- `examples/carousels.html` is a game's season page with tabs, a news carousel, a menu that follows its list, a strip of
  rewards that starts at the current one, and bars that fill as they come into view. It has no code. Try it with
  `cargo run -p ruin --features cli -- view examples/carousels.html`.
- Mouse, touch, Tab, arrow keys, Enter and a gamepad's d-pad work the buttons and markers. The test of what a Steam Deck's
  d-pad can reach passes on the sample.
- Screen readers get buttons, links or tabs, with names from `content: "" / "The name"`.
- Each step of the tests (`document/tests/carousel.rs`, `document/tests/triggers.rs`) is compared with a frame drawn from
  scratch, and what they expect was measured in Chrome 159 where Chrome has the feature.
- A button's or marker's text can count (`content: counter(slide)`), and so can what a screen reader says for it.
- C, C# and Lua name the new pseudo-elements in events (`RUIN_PSEUDO_SCROLL_MARKER` and the others).

## Choices that are easy to change

- **Focus stays on a marker that's pressed.** Browsers put Tab's next stop inside the element it leads to. With a gamepad
  it's better to go on to the next marker. (`Document::activate_scroll_part`)
- **A button that runs out of room keeps the focus** while it's `:disabled`, so pressing on doesn't lose the place.
- **A button scrolls 87.5% of the view,** as Page Down does. A smooth scroll counts as being where it's going.
- **Nothing on the page's own scrolling:** the host scrolls the page, so `html` gets no buttons or markers, and answers
  `scroll-state()` as a box with nothing to scroll. A `view()`
  trigger there counts as in view, so what waits to appear shows rather than staying hidden for good.
- **`scroll-initial-target` moves the nearest scroll container only,** as Chrome does, and stays put until it's scrolled.
- **`overflow: hidden` is scrolled by its style and the app, not by hand,** when it has scroll snap, a marker group,
  scroll buttons or `container-type: scroll-state`. Any other `overflow: hidden` box still only clips, so pages pay nothing for it.
- **What's snapped to is where a scroll container is going,** from the moment it's sent there, so an item lights up as soon as
  it's chosen. With several in the same place it's the first, as in Chrome.
- **Buttons are laid out after their scroll container, and Tab goes to the markers, the buttons and then the content,**
  as in Chrome 159. The draft standard has the buttons before it.
- **An animation whose trigger is taken away stays as it was.** So does one that's `paused` when its trigger fires.

## Not built

- `::scroll-button(prev)` and `(next)`, pseudo-elements inside a button or a marker, and `timeline-trigger-range`: no browser
  has them yet (Chrome 159 doesn't), so there's nothing to compare with.
- `::column::scroll-marker`, which Chrome has: a marker for each column of a multi-column box, such as a book's pages.
- **Right-to-left carousels:** Ruin can't scroll to what overflows to the left yet, with or without any of this, so both of a
  right-to-left carousel's buttons are disabled. Its boxes are placed as Chrome has them.
- `scroll-state(stuck)`, which needs `position: sticky`.
- Each is a diagnostic or listed in design.md's Status. (More than one timeline for a trigger needs nothing: the draft
  now gives a trigger one.)
- Parts have no implicit anchor. Give the scroll container an `anchor-name` and the button a `position-anchor`.

## Untested

- A real gamepad, a real touchscreen and a real screen reader: the tests send their events, and nobody has held one.
- (Tested on Linux here: Ruin's own tests, `ruin-css`, `ruin-layout`, `ruin-paint`, the C API, the command, the smoke test on the CPU and
  a software GPU, conformance, which is unchanged, and clippy. On 2026-12-25 it merged with `main` at 56b83849 without conflicts, and the
  first three pass there too.)
- The whole GPU comparison suite: only the smoke test was drawn on a (software) GPU here. No drawing code changed.
- macOS and Windows, and how fast it is on a CI runner. In a rough try here, scrolling a carousel with 100 markers took
  0.02 ms an update and one with 1,000 took 0.35 ms, against 0.002 and 0.006 ms without markers.
  A strip of 1,000 items that each ask whether they're snapped to took 0.27 ms, against 0.04 ms, and one of 100 took 0.04 ms.
- Virtual lists with markers: only the rows that are there have one, so a group would show markers for those alone.
