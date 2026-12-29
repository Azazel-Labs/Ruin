Names of Ruin's own that a proposal for CSS has too follow the proposal, with `-ruin-` in front until browsers ship it:
`:-ruin-drag` (was `:dragging`), `:-ruin-drop` and `:-ruin-drop(active)` (were `:drop` and `:drop(active)`), and
`display: -ruin-layout(<name>)` (was `layout(<name>)`). The old names still work in this release and go in
the next breaking one: `ruin check` points them out and `ruin upgrade` changes them.

The [list of what Ruin adds to CSS](https://azazel-labs.github.io/Ruin/conform/#additions) names the closest proposal for
each addition, how far along it is, and how Ruin's differs.

<!-- upgrade: css state drop is -ruin-drop -->
<!-- upgrade: css state dragging is -ruin-drag -->
<!-- upgrade: css display layout is -ruin-layout -->
