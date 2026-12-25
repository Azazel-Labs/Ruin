# Appearing, moving and changing pages

How three things browsers and their libraries do apart are one in Ruin: `@starting-style`, layout animation (FLIP) and
view transitions. A prototype, on a branch: the [status](#status) says what works, what isn't tested and what's next.

## One idea

A CSS transition goes from the style an element had to the one it has. Three changes a page makes have no "had":

| What changed | What's missing | Where the before comes from |
|---|---|---|
| Something appears | A style before | `@starting-style` says it |
| A box moves or grows because of something else | A place before | The last layout has it: `transition: layout` |
| The page becomes another | A picture before | The last display list has it: a view transition |

So each gives the change a before, and then it's a transition as any other: a [track](../crates/ruin-css/src/style/transition.rs)
on the document's clock, with its easing, delay and events, turned back on its way as CSS turns transitions, the same
at the same time however the page got there. The page is always *at the end* already: styled, laid out, hit and read as
what it has become, with only its drawing on the way. Nothing is styled or laid out while they run.

That fits a game as it does an app. The game changes its state and the markup that shows it, at once and in any order;
nothing waits for an animation to be over to go on, and what's under the pointer is what's drawn there.
