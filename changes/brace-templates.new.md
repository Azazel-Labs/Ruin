Ruin pages can use `{name}` in text and attributes, `{if …}…{else}…{/if}` for branches and
`{for item in items key item.id}…{/for}` for lists. Define a component with
`<template name="player-card">`, pass it a record with `<player-card player="{person}" />`
and place caller content with `<slot>`. Existing double-brace text and `data-*` bindings still work.
