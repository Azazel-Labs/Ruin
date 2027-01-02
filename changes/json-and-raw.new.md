Values in markup can be objects and lists, and `json(...)` writes them as JSON: `data-options="{{json({speed: speed, loop:
true})}}"`. They go to functions and components too: `<x-card who="{{ {name: 'Ada'} }}">`. Nothing between `{{raw}}` and
`{{/raw}}` is read as a binding, for text that has double braces of its own.
