**A way of your own to write Ruin.** Markup and immediate mode aren't the only ways any more: a game can add one, in Rust or
over the C API. `ruin::reconcile` and `ruin_reconciler_*` take the whole page each time and change only what differs, so
elements keep their focus, scroll offset and typed text. Mistakes are reported at the author's own line, and the page
can be edited while it's open. The [guide](docs/front-ends.md) shows a small one in Rust, and Lua with HTML and CSS in
it, as TSX has HTML in TypeScript.
