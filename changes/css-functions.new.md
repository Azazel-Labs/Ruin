**Style sheets can define functions, pick values by conditions, and count from the parent.** `@function --pad(--n) { result: calc(var(--n) * 4px); }` names a value to reuse as `padding: --pad(3)`, `if(style(--tone: warm): orange; media(width < 600px): black; else: gray)` picks one where it's used, and `inherit(--depth, 0)` reads the parent's custom property.

- A call that comes to nothing says why: no such function, a missing argument, a value of the wrong type, or a cycle.
- They work in `@keyframes` too, with each element's own values: `to { rotate: random(-10deg, 10deg) }`.
- `@container` in a function's body asks how big the container around the element is.
