# Transition notifications

Enable `Document::set_event_log(true)`, call `update`, then read `Document::transition_events()`.
Every reader sees the same list until the next update. Each `TransitionEvent` contains its target node,
pseudo-element, property name, kind and active elapsed seconds:

- `Run`: a transition was generated, including during a positive delay.
- `Start`: it reached its active interval. A negative delay contributes its initial active offset.
- `End`: it completed, with the duration as elapsed time.
- `Cancel`: it was replaced or stopped, with active time at cancellation, excluding delay.

The phase changes and elapsed values follow [CSS Transitions 2](https://www.w3.org/TR/css-transitions-2/#transition-events).
An update that skips a whole delayed transition reports Start then End. Reversal cancels the previous track
and starts the replacement with its actual shortened duration. Zero duration with a positive delay produces
Run, then Start and End together; a nonpositive combined duration produces no track or events.

Notifications follow live updates, not calls to `set_time` or the fresh-frame reference renderer. Attaching a
reader starts from the current state without replaying Run/Start for transitions already active. Disabling
the application log clears its notifications and cursor. Inspector observers remain independent: pausing one
discards its new records without replay on resume; clearing one does not clear another reader's history.

Full stylesheet replacement reconciles running transitions against the previous frame, using the same logic
as incremental edits. Hiding an ancestor cancels its descendants' transitions. Newly rendered elements do not
transition from an old hidden style; `@starting-style` is not implemented. A removed target's cancellation keeps
its stale generational ID; check that a node still exists before inspecting it. Generated targets identify
their authored owner and exact pseudo-element, including nested markers. Registered effect parameters use
their custom-property names, such as `--glow-strength`; this typed effect behavior is a Sprig extension.

The C API exposes `SprigTransitionEvent`, `sprig_document_transition_event_count` and
`sprig_document_transition_event`. Enable the existing document event log first. The property string is UTF-8
and NUL-terminated, borrowed until the next call on that document; copy it to retain it. Seconds are independent
of pixel scale. The shared inspector's event history includes these notifications without enabling the
application log.

## Scope and differences

This is a frame notification API, without DOM dispatch, bubbling, handler callbacks or `CSSTransition` objects.
The event list has deterministic node/property order, not browser DOM composite order. Each replaced track's
cancellation precedes its replacement's Run/Start. Across different tracks it is not a wall-clock event queue.

Border colors have independent side tracks and report `border-top-color`, `border-right-color`,
`border-bottom-color` and `border-left-color`, even when selected by a shorthand or `all`, as required by
[CSS Transitions 1](https://www.w3.org/TR/css-transitions-1/#Events-TransitionEvent-propertyName).
Corner radii likewise report their individual `border-*-radius` longhands. The same transition families and
paint limitations described in [Animation](design.md#animation) apply. Events describe the actual retained
tracks; they do not certify full browser animation/cascade parity. Use a forward-moving document clock for
lifecycle notifications. Completed tracks are retired; setting the clock backwards is not a Web Animations
seek/replay API, particularly for readers attached after a transition started.

With no application log or development observer, no transition snapshots are built. Enabled readers reuse
their buffers and merge sorted tracks in linear time. The notification API itself adds no renderer records,
GPU bindings or shader work. This is an implementation property, not a benchmark result.

## Evidence

[The browser fixture](fixtures/transition-events-oracle.html) pauses real CSS transitions and seeks to fixed
times. Open it in a browser and wait for the output, or evaluate `window.done` through a headless test runner.
[Captured Chrome 158 output](fixtures/transition-events-oracle.txt) covers nine scenarios and 28 notifications:
positive/negative delays, zero duration, skipped intervals, cancellation during delay/active playback, hiding,
removal and reversal. The document tests compare every recorded kind, property and elapsed value. Rust/C tests
also cover late subscriptions, independent paused observers, full rebuilds, nested marker targets, effect
parameters and incremental/fresh-frame equivalence. These are correctness checks, not timing benchmarks.

[The border-color fixture](fixtures/border-colors-oracle.html) and its
[Chrome 158 output](fixtures/border-colors-oracle.txt) add five scenarios, 40 sampled sets of side colors and
48 longhand notifications. They exercise shorthand/longhand precedence, `all`, independent delays and a
zero-duration side. Tests compare every color sample and event; additional tests cover independent reversals,
keyframe clocks, important sides, C notifications and inspector values. GPU tests compare CPU, retained and
fresh frames for solid, dashed, dotted and double borders at two scales, including transparent colors.

[The corner-radius fixture](fixtures/corner-radii-oracle.html) and its
[Chrome 158 output](fixtures/corner-radii-oracle.txt) add five scenarios, 40 sampled sets of pixel radii and
48 longhand notifications. Tests compare the events and render static reference frames from every sampled
set, including overlapping corners. Separate tests cover one-corner reversal, a static corner changing while
another animates, C/inspector reports and independent percentage keyframes across inline fragment resizing.
Sprig still draws circular corners with width-relative percentages; elliptical CSS radii remain outside this
coverage. See the geometry limits in [Animation](design.md#animation).
