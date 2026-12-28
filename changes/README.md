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
- When pages that were fine get an error on purpose, the note says `<!-- allow: pages -->`, which isn't shown in the
  changelog, and the check of that lets it pass. A note can't allow a change to be slower or larger: that takes the
  maintainer's OK ([What may cost more](../RELEASING.md#what-may-cost-more)).
- Correct a note until its release is out. After that it stays until the next release takes it away: leave it.

`python scripts/changes.py` checks the notes and prints the release they'd make. A change that nobody would notice,
such as a test or a refactoring, needs no note, and goes out with the next release that has one.
