# Functions, conditions and scopes

Status: a prototype on the branch `claude/project-thread-510rre`. This page is what a style sheet can now do to reuse and
limit its own rules, why it's built as it is, what it doesn't do yet, and what's next.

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
  for one value. Past them the value is invalid and a diagnostic says so.
- **A scope is a selector and a list of roots.** As the sheet is read, `img` in a scope becomes `:where(:scope) img`,
  as nesting is flattened, and matching tries it against each root the element is in. An element's roots are found
  once and remembered while its rules are matched. A sheet with no `@scope` skips all of it.
- **An attribute can't give or choose a URL,** as the standard has it, so a page can't tell an attribute's value to a server. The
  evaluator remembers that a value came from one until the declaration is done.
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
| `css-mixins/functions`, `css-values/if-*` and `inherit-*` | 481 | 490 |
| `css-values/attr-*` | 261 | 294 |
| `css-cascade/scope-*` and `at-scope-*` | 181 | 195 |
| `css-cascade/revert-rule-*` | 17 | 24 |

Tests of parsing and CSSOM read no style, so they aren't counted: Ruin has no CSSOM. `random()`'s tests aren't counted
either, as most compare numbers that each browser draws for itself. Those with one right answer (`random(100, 10)`,
`fixed 0.5`) were compared, and those that differ have an infinite, `NaN` or unresolvable argument, or divide one
percentage by another. Chrome doesn't have `random-item()` yet, so its tests can't be recorded: most of what they check is
copied into `cascade/tests/random.rs`, and passes there.

What fails:

- **Functions and `if()`:** `display: table-cell` in `supports()`, as Ruin has no tables (5), `revert-layer` and
  `revert-rule` as a function's result (2), a `style()` container query (1), and a rule deleted by CSSOM (1).
- **`attr()`:** an attribute's value followed through transitions, animations and `@starting-style` (about 13), units of
  the font's own sizes, which the runner has no fonts for, and `type(<image>)` and `type(<url>)`.
- **`@scope`:** `@import ... scope()` and `@starting-style`, which Ruin doesn't have at all, and what the runner can't do
  (`<link>`, constructed sheets, animations).
- **`revert-rule`:** a cycle with `revert-layer` (2, in a tentative test), and rules in a shadow tree (5).

Beside those, unit tests are in `style/function/tests.rs` and `style/cascade/tests/{calls,layers,random}.rs`; a live document
is compared with a fresh one as elements move in and out of scopes, and functions' inputs change,
in rules and in keyframes (`document/tests/scoped.rs`); and the smoke test has a tile for each.

## Not done

[design.md](design.md)'s Status section lists what differs from the standard. The larger ones:

- None of the functions work in `@position-try`: a warning says so.
- `style()` queries in `@container`, in functions or out. `if(style())` does what they'd do for the element itself.
- An attribute's value isn't followed through a transition or an animation, so one can still choose a URL that way.
- `scope()` on `@import`, as Ruin has no `@import`.

- The inspector points at a rule's place in its sheet, but doesn't say which `@scope` it's in, or that a nearer root won.

Not measured: speed. No bench has a sheet that uses these, and those that don't should cost nothing more, which
CI's bench has to confirm. CI hasn't run on this branch. Nothing was tried on Windows, macOS or a GPU.

## With compiled style sheets

The branch `claude/project-thread-552zwn` ([compiled-css.md](https://github.com/Azazel-Labs/Ruin/blob/claude/project-thread-552zwn/docs/compiled-css.md))
writes a parsed sheet into the program as bytes. Merging the two conflicts in one place, `style/mod.rs`, but then doesn't
compile, by its design, until its list of types (`style/compiled/types.rs`) has what's new here:

- `Function`, `Parameter` and `Local` in `style::function`, and `Scope` in `style::scope`. `Local::container` is a place in
  the sheet's own containers, as a rule's is.
- `CssWide::RevertRule`, and `Component::String` and `Item::String` for `@property`'s `<string>`.
- `StyleSheet::functions` and `scopes`, `Rule::scope` and `Pseudo::ScopeRoot`. `Rule::scope` and `Scope::parent` are places
  in the sheet's own lists, so they need no change when read.
- Not `StyleSheet::owner`: that's the element a `<style>` is in, which the document sets.

The rest needs nothing. `if()`'s media queries are media groups like any other's. A value with a call or `random()` in it is
text (`Decl::Pending`), as one with `var()` is. So a compiled sheet saves less on such values, and working them out costs
what it does today. If that shows up, both kinds of sheet would gain from keeping the value's tokens instead of its text.
`style!` and `InlineStyle` take a call wherever they take `var()`, though a `random()` or a call there should get a test.

## What's next

1. **Run the Nightly and the bench on this branch,** then land it as the commits it has: functions, `if()` and `inherit()`,
   then `@scope`, `random()`, `attr()`, `revert-rule`, `random-item()` and keyframes. Each stands by itself. The notes in `changes/` are written.
2. **Join it with compiled sheets,** whichever lands second: the types above, and the round trip that branch does for every
   sheet the tests parse covers them.
3. **Follow an attribute through transitions, animations and custom properties,** before `attr()` lands if pages Ruin opens
   may be someone else's: a mark on the custom property that has it, kept as it's sampled.
4. **`style()` in `@container`,** which has no use of its own yet but shares its tests with `if()`'s.
5. **The inspector says which `@scope` a rule is in,** and which branch of an `if()` was taken.
6. **A host's seed for `random()` and `random-item()`,** for new numbers each time a page opens.
