Double braces such as `{{name}}` and the old `data-if`, `data-for`, `data-attr-*`, `data-on-*`,
`data-class-*`, `data-style-*`, `data-value`, `data-checked` and `data-t` bindings are errors.
Run `ruin upgrade` to preview the switch to `{name}`, `{if …}…{/if}`, `{for …}…{/for}` and
bound attributes, then `ruin upgrade --write` to apply it. Review conditionals that need to keep
control state and use `hidden="{!visible}"` for those.

<!-- upgrade: with brace-bindings -->
<!-- allow: pages -->
