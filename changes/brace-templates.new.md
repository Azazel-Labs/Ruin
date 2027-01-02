Ruin pages can use `{{name}}` in attributes as in text, `{{if …}}…{{else}}…{{/if}}` for branches and
`{{for item in items key item.id}}…{{/for}}` for lists. Single braces are text, so JSON, code and `{0}` need nothing around them,
and `ruin check` warns of a `{name}` that was probably meant to have two. Define a component with
`<template name="player-card">`, pass it a record with `<player-card player="{{person}}" />`
and place caller content with `<slot>`.
