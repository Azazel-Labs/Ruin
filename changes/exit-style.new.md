**What's taken out of the page can leave by itself.** `@-ruin-exit-style { opacity: 0; transform: translateX(100%) }` in a rule
with a transition says where an element goes when it's removed, as `@starting-style` says where it comes from. The
element is gone at once, with nothing to wait for or clean up: a picture of it fades, moves, shrinks, blurs or plays keyframes
where it was.
