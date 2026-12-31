# Notes on what changed

Each change that someone using Ruin would notice brings a small file here, in the same commit. The next release's
version and its [changelog](../CHANGELOG.md) section are made of these files, so nobody edits either by hand, and work
that lands at the same time doesn't collide.

Name it `what-changed.KIND.md`:

| Kind | For | The next version |
|---|---|---|
| `breaking` | Code or pages that worked before need a change | 0.217.0 → 0.218.0 |
| `new` | Something Ruin couldn't do | 0.217.0 → 0.218.0 |
| `fix` | Something that was wrong, slow or unclear | 0.217.0 → 0.217.1 |

The highest kind that's waiting decides. A change that breaks one thing and adds another brings two files, with the
same name: `emoji.new.md` and `emoji.breaking.md`.

Write for the person using Ruin, not about the code:

```md
An empty text field keeps the height of a line of its text, so deleting its text no longer moves what's beside it.
```

- A plain paragraph becomes one line of the list. Several lines, each starting with `- `, stay as they are.
- A paragraph that starts in `**bold**` goes to the top of the section, above the list. Keep that for what people
  would come for.
- A `breaking` note says what to do instead, and names what breaks in backticks: ``Breaking: `Shading` gains `Boxes`.
  A renderer that matches on every `Shading` needs an arm for it.`` CI fails when the API breaks and no note names it.
- A `breaking` note also has a line for `ruin upgrade`, which changes people's projects for them. It isn't shown in the
  changelog. With a new name, say which it is; when the command can't help, say why:

  ```md
  <!-- upgrade: css property -ruin-old is -ruin-new -->
  <!-- upgrade: none, a compiler finds it -->
  ```

  Then `python scripts/changes.py --rules` writes the rules where the command reads them, and CI fails when they aren't
  there. [What a rule can say](#rules-for-ruin-upgrade) is below. A `new` note can have one too, when an old name still works.
- When pages that were fine get an error on purpose, the note says `<!-- allow: pages -->`, which isn't shown in the
  changelog, and the check of that lets it pass. A note can't allow a change to be slower or larger: that takes the
  maintainer's OK ([What may cost more](../RELEASING.md#what-may-cost-more)).
- Correct a note until its release is out, also one that isn't yours, when your change makes it untrue: CI fails when a
  note says that a type `gains` a field or variant that it doesn't have. After that it stays until the next release takes
  it away: leave it.

`python scripts/changes.py` checks the notes and prints the release they'd make. A change that nobody would notice,
such as a test or a refactoring, needs no note, and goes out with the next release that has one.

## Rules for `ruin upgrade`

The command changes a name only where it can't mean anything else, so an old name has `ruin` in it, or a place where only
Ruin reads it. Each rule is a line of its own:

| Rule | What it does |
|---|---|
| `css property -ruin-old is -ruin-new` | Replaces it wherever CSS names it: declarations, `transition`, `@supports` |
| `css state old is -ruin-new` | The pseudo-class `:old` |
| `css display old is -ruin-new` | The function in `display: old(...)` |
| `css part ruin-old of range is -ruin-new` | An element in a form control (`checkbox`, `switch`, `range` or `select`) that is a pseudo-element now: `input > ruin-old` becomes `input::-ruin-new` |
| `html attribute old is new` | An attribute's name |
| `code name ruin_old is ruin_new` | A function or constant of the C API, in any language |
| `about page property perspective: what to do` | Changes nothing, and lists each place that sets the property on `:root`, `html` or `body` |
| `about files gd: what to do` | Says it once to a project that has files with this ending |
| `with linked-addresses` | A change with code of its own in `crates/ruin/src/bin/ruin/upgrade`, for what a line can't say. It needs a test there |

Try it on a project from before the change: `cargo run -p ruin --features cli -- upgrade FOLDER --from 0.220`.
