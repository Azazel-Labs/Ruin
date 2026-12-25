# Remote inspection: where this branch stands

A note for picking the work up, to delete before it lands. The plan is
[Remote inspection in design.md](design.md#remote-inspection) (milestone G25), and how to use it is in
[inspector.md](inspector.md#a-page-on-another-device).

## Try it

```sh
cargo run -p ruin --features cli,inspector,remote -- view examples/leaderboard.html --remote
cargo run -p ruin --features cli,inspector,remote -- inspect 127.0.0.1:7878
```

## What works

Between two programs over TCP, each seen working:

- Hello, with versions, pages and the code; a captured frame, in the inspector and with `ruin capture --from`.
- The elements, and the picked one's properties, styles, cascade and motion, as they change.
- What happens in the page: input, animations and transitions. With Pick on, what's under the pointer is picked as it
  moves.
- What each frame took, recorded as it runs, and which elements it cost.
- Trying styles, classes and attributes on the device, undoing them, and outlining the picked element there.

The app was run with the CPU renderer, and with the GPU one on Mesa's software Vulkan. Ruin's own tests, Clippy and the
docs pass on x86-64 Linux with `inspector,window-software,remote`.

### Pages compiled ahead, for a Playdate and the like

`ruin_small::inspect` is a debug module for the device, and `ruin-small-inspect` passes what it says to `ruin inspect`:
the device's screen, what it drew again, why and how long that took, and a copy of the page to look into. [How to try it
with no Playdate](../examples/playdate/README.md#looking-into-it). It adds 4 KB to the Playdate's 66. The menu's own library
answered it in the repository's stand-in for the console.

Choices there: the device speaks in lines of text and only when asked, sends no names, and nothing can be changed from
the computer. The computer needs the HTML file the program was built from.

## A fix that can land by itself

"Text beside a value that changes stays in its place when their box is kept at the right" is a bug main has too, found by
comparing the Playdate's page with its copy. It touches nothing of remote inspection: cherry-pick that commit.

## What's untested

- A real graphics card, and any system but Linux. `remote,reflector` type-checks for Windows, Android, iOS and
  WebAssembly, no more than that.
- A phone (the Android and iOS samples type-check with it, and no more), a console, or two computers on a real network: both ends were always on one machine.
- A real Playdate: its program with the module builds for the chip, no more.
- A real serial port. The packets that make up for a link that loses bytes were tested against a made-up bad link.
- CI: no run was started for this branch. Merged with main of December 25 it has no conflicts, and the
  tests of remote inspection and the small devices pass.

## What's next

1. The renderer's own costs for a remote frame. What's shown is counted on the device as if the frame were drawn afresh.
2. A phone, over the cable, which needs no code: `cargo xtask android --run --inspect`, then `ruin inspect
   127.0.0.1:7878`. On a network, an app has to show its code itself (`AppFrame::remote().code()`), as a phone shows
   nobody what's printed.
3. The small module (above) on a real Playdate, and in the other examples for small devices.

## Choices made, all easy to change

- `remote` is a feature of its own, off by default. It brings `inspect` and `event-trace`, but no widgets.
- The device sends the page's side of a capture, and the viewer builds the draws from it. It's less to send, and less
  code on the device.
- Both ends must have the same protocol version. Message kinds one end doesn't know are skipped.
- On this device alone no code is asked for. On a network it's six characters, and five wrong ones lock the device
  until it makes another (`Device::renew_code`).
- Changes from the viewer are allowed unless the app calls `Device::set_read_only(true)`. They stay until undone or
  the page reloads.
- Events are told of from when their section is first shown, whichever section is shown after that, until Pause.
- An idle app looks for messages every 100 ms, and every 10 ms while it sends.
- Element costs are counted on 1 frame in 20.
- Source files open only when they exist on the viewer's computer.

## Know before relying on it

- **The link isn't encrypted.** Whoever can read the network can read the page and the code.
- **Inspect only devices you trust.** The viewer refuses frames with impossible numbers, but one made to do harm can
  still hang it or use up its memory.
