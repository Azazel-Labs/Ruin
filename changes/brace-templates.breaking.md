Double braces such as `{{name}}` and the old `data-if`, `data-for`, `data-attr-*`, `data-on-*`,
`data-class-*`, `data-style-*`, `data-value`, `data-checked` and `data-t` bindings are errors.
Run `ruin upgrade` to preview the switch to `{name}`, `{if …}…{/if}`, `{for …}…{/for}` and
bound attributes, then `ruin upgrade --write` to apply it. Review conditionals that need to keep
control state and use `hidden="{!visible}"` for those.

A single brace in a bound page is no longer text, in an attribute such as `data-options='{"speed": 3}'` too. Write
`{'{'}` and `{'}'}` to show one. `ruin upgrade` does that for JSON, code and `{0}` in pages that still have the old
bindings, and lists what could be a binding for you to look at.

<!-- upgrade: with brace-bindings -->
<!-- allow: pages -->
