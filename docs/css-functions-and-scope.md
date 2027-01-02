# Functions, conditions and scopes

What a style sheet can do to reuse and limit its own rules, why it's built as it is, and what it doesn't do yet. The guide's
[CSS chapter](guide.md) has how to use each.

```css
@function --pad(--n <number>: 1) returns <length> {
  result: calc(var(--n) * 4px);
  @media (width < 600px) { result: calc(var(--n) * 3px); }
}

@scope (.card) to (.content) {
  :scope { padding: --pad(3); }
  img { border-radius: --pad(2); }
}

li {
  --depth: calc(inherit(--depth, 0) + 1);
  color: if(style(--depth > 2): gray; media(prefers-contrast: more): black; else: #333);
  rotate: random(-2deg, 2deg);
  width: attr(data-width px, 100px);
}
```

| | What it does |
|---|---|
| `@function --name(...)` | A value with parameters, which can have types and defaults. Called by its name wherever `var()` goes |
| `if()` | The first value whose `style()`, `media()` or `supports()` test holds, with `not`, `and`, `or` and `else` |
| `inherit(--name, fallback)` | The parent's value of a custom property; in a function, its caller's |
| `@scope (start) to (end)` | Rules for what's inside `start` and not inside an `end` in it. The nearest start wins a tie |
| `attr(name type, fallback)` | An attribute as a string, a number, a length or other unit, a color or another type |
| `random(min, max, step)` | A number for each element that stays the same, or one shared by a name |
| `random-item(key, a, b, ...)` | One of its items, in the same way |
| `revert-rule` | The value the element's other rules give a property, as if this rule didn't set it |

All of the functions work in `@keyframes` too, with the values of the element that plays them.

## Choices

- **One evaluator for `if()`, `inherit()`, `attr()`, `random-item()` and functions** (`style::cascade::calls`). A function's body has custom
  properties of its own, and they may hold any of the others, so each call is a frame over its caller's, with the element
  at the bottom. Cycles are found through all of them together, as the standard's tests want.
- **A call is worked out once, where it's written.** After an element's custom properties are cascaded, none has a call
  left in it, only `var()`. So children inherit the value, not the call, and reading a variable stays as cheap as it was.
- **There are limits,** since a function can make text that doubles at each call: 48 calls deep, 4,096 steps and 64 KB
  for one value, and 4 MB of text read to work it out, counting a long function or custom property each time it's asked
  for. Past them the value is invalid and a diagnostic says so.
- **A scope is a selector and a list of roots.** As the sheet is read, `img` in a scope becomes `:where(:scope) img`,
  as nesting is flattened, and matching tries it against each root the element is in. An element's roots are found
  once and remembered while a page is styled. A page with no `@scope` skips all of it. The rules that alike elements may
  match are still found once for all of them (`cascade::kinds`): those in a scope are tried on each, as those in a
  container are.
- **An attribute can't give or choose a URL,** as the standard has it, so a page can't tell an attribute's value to a server. The
  value itself says that it came from one, in a comment before it that no parser sees (`style::told`). So a custom property
  has it, and so do what inherits it, what a transition or an animation passes through, and what an `if()` chooses by it. A
  page with no `attr()` pays nothing for it.
- **`@container` in a function is asked when it's called,** of the containers the last layout had, as rules in one are.
  A page with such a function lays out and styles again when an answer changes, as one with `@container` rules does.
- **Keyframes are worked out for each element that plays them,** as its animation starts and when anything is styled again.
  Keyframes with none of these in them cost one look at their text.
- **`random()` is worked out, not drawn:** a hash of its name, the property and the element. Nothing has to be remembered,
  a restyle gives the same number, and a page looks the same in each test and recording. The standard has new numbers
  each time a page opens. A number that the host gives to the document would do that, and could default to today's.
- **`if(media())` in a rule makes the rule follow the media query** as if it were in an `@media`, so a resize restyles only
  when an answer changes.

## How it's tested

The standards' own tests of these read styles with JavaScript, which `ruin-conform --wpt` doesn't run. So
[`conform/wpt-reads`](../conform/wpt-reads/README.md) records what each test reads in a browser, and Ruin's cascade
styles the same pages. At the revision in `conform/wpt/revision.txt`:

| | Pass | Of those that read a style Ruin has |
|---|---|---|
| `css-mixins/functions`, `css-values/if-*` and `inherit-*` | 484 | 490 |
| `css-values/attr-*` | 278 | 302 |
| `css-cascade/scope-*` and `at-scope-*` | 182 | 202 |
| `css-cascade/revert-rule-*` | 17 | 24 |

`scope-pseudo-element-matching.html` crashed the browser that recorded them, so it's left out. Tests of parsing and CSSOM read no style, so they aren't counted: Ruin has no CSSOM. `random()`'s tests aren't counted
either, as most compare numbers that each browser draws for itself. Those with one right answer (`random(100, 10)`,
`fixed 0.5`) were compared, and those that differ have an infinite, `NaN` or unresolvable argument, or divide one
percentage by another. Chrome doesn't have `random-item()` yet, so its tests can't be recorded: most of what they check is
copied into `cascade/tests/random.rs`, and passes there.

What fails:

- **Functions and `if()`:** `revert-layer` and `revert-rule` as a function's result (2), a `style()` container query (1), a
  rule deleted by CSSOM (1), and `supports()` of values that Ruin doesn't have (2).
- **`attr()`:** units of the font's own sizes, which the runner has no fonts for, `type(<image>)`, `type(<url>)` and
  transforms, an animated value, as the runner has no clock, and an `image-set()` with an attribute's color in one image
  and a URL in another (2), where Ruin leaves the URL out and says so. In none does an attribute give or choose a URL.
- **`@scope`:** `@import ... scope()`, shadow trees, and what the runner can't do (`<link>`, `@import`, constructed sheets, animations).
- **`revert-rule`:** a cycle with `revert-layer` (2, in a tentative test), and rules in a shadow tree (5).

Beside those, unit tests are in `style/function/tests.rs` and `style/cascade/tests/{calls,layers,random}.rs`; a live document
is compared with a fresh one as elements move in and out of scopes, and functions' inputs change,
in rules and in keyframes (`document/tests/scoped.rs`); and the smoke test has a tile for each.

## Not done

[design.md](design.md)'s Status section lists what differs from the standard. The larger ones:

- None of the functions work in `@position-try`: a warning says so.
- `style()` queries in `@container`, in functions or out. `if(style())` does what they'd do for the element itself.
- `scope()` on `@import`.
- `random()` and `random-item()` have no seed from the host, for new numbers each time a page opens.
- The inspector points at a rule's place in its sheet, but doesn't say which `@scope` it's in, or that a nearer root won.
