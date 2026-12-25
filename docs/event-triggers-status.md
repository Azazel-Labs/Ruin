# Animations that input starts: where this branch is

A note for picking this up on `claude/project-thread-o2bl1b`, written on 2026-12-25. Take it out when the branch lands:
the guide, the design and the change notes say what stays true.

It's built on `claude/project-thread-9lgovz` (carousels), which has timeline triggers already: land that one first, or
the two together. See [its note](carousels-status.md). An earlier version of my own timeline triggers isn't here,
as that branch's were checked against Chrome 159.

## What works

- `event-trigger`, with `event-trigger-name` and `event-trigger-source`: `click()`, `dblclick()`, `pointerenter()`,
  `pointerleave()`, `pointerdown()`, `pointerup()`, `keypress()`, `focusin()`, `focusout()`, `input()` and `change()`
  play, pause, turn round and reset any animation that names the trigger.
- Try it: `cargo run -p ruin --features cli -- view examples/triggers.html`. It's a quest's reward screen with no code:
  coins, cards that lift and turn back halfway, a panel that folds, and cooldowns. A gamepad works it too.
- What timeline triggers gained: `view()` and `scroll()` follow a page its host scrolls (`Document::set_page_scroll`)
  where they counted as always in view, `timeline-trigger-range`, several animations of one name on an element that each
  answer to a trigger of their own, and `animationstart` when a trigger plays an animation again.
- `document/tests/event_triggers.rs` compares each step with a frame drawn from scratch. The smoke test has a tile.

## Choices that are easy to change

- **An event is only the element's it happened to,** as the draft has it: pressing a card's picture isn't the card's
  `pointerdown()`. Whether events should bubble is an open question there. A click is the exception: it's also the
  button's or link's it activates, or a button with an icon in it would miss half its clicks. (`trigger_click` in
  `document/input/trigger.rs`)
- **Keys go to what's focused, or the body with nothing focused.** So `body { event-trigger: --one keypress("1") }`
  stops hearing 1 once a button has the focus. For a game's hotkeys that's a poor fit, and the first thing I'd change
  if the draft settles on bubbling.
- **What input did waits for the next update,** then happens in order at that frame's time. A click and its undoing
  within a frame both count.
- **Every user's input counts alike.** Two players hovering one card: the first to leave puts it down.
- **A paused animation (`animation-play-state`) ignores its triggers,** as in the carousels branch.

## Not built

- More than one timeline for one trigger.
- A `click()` for a checkbox changed with the space bar or a gamepad (it's an `input()` and a `change()`), and
  `keypress()` for keys that type nothing, such as the arrows, which browsers' `keypress` leaves out as well.
- Events apart for two animations of one name on an element: they share `animationstart` and the others.

## Untested

- Against a browser: none has event triggers yet, so the draft is all there is to go by. The web-platform-tests may
  have some; I had no access to that repository from here.
- A real gamepad, touchscreen, macOS, Windows, and how fast it is. A page with no event trigger should pay one look at
  an empty list for each input.

## What's next

1. Land the carousels branch, then this one.
2. Try it on a real game's menu: is `event-trigger` on the button and `animation-trigger` elsewhere enough, or do
   sounds and haptics want the same hook?
3. Run the web-platform-tests for `animation-triggers` once a browser passes them.

## Clashes with the other branches

Merging this one meets the same files as merging the carousels branch alone does, so it makes none worse in number:

- `claude/project-thread-e1u9bd`: `docs/design.md` and `docs/css-backlog.md`. Make the backlog anew rather than merge it
  (`node conform/compatibility/backlog.js`, after a conformance report).
- `claude/project-thread-xsy9fp`: the cascade (`cascade.rs`, `cascader.rs`, `selector.rs`, `style/mod.rs`),
  `generated.rs`, `document/update.rs`, the smoke page, `ruin_paint.hlsl` and the backlog. `update.rs` is close to the
  1500 lines a file may have. It was over on the carousels branch, so I moved `catch_up_animations` to `clock.rs`.
