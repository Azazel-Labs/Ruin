The old `data-if`, `data-for`, `data-attr-*`, `data-on-*`, `data-class-*`, `data-style-*`, `data-value`, `data-checked` and
`data-t` bindings are errors. Run `ruin upgrade` to preview the switch to `{{if …}}…{{/if}}`, `{{for …}}…{{/for}}` and bound
attributes such as `class:low="{{health < 20}}"`, then `ruin upgrade --write` to apply it. Review conditionals that need to keep
control state and use `hidden="{{!visible}}"` for those.

`{{name}}` in text stays as it is, and it works in attributes now too: one such as `title="{{name}}"` was text, and is the value.
Single braces are text, as they were. A function of your own named `json` needs another name.

<!-- upgrade: with brace-bindings -->
<!-- allow: pages -->
