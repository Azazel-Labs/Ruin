# The careful review

The last thing between a commit and a release ([RELEASING.md](../RELEASING.md)). By now every test has passed, and so
have the [careful checks](../.github/workflows/careful.yml). What's left is what a script can't judge: whether the
change does what its note says, whether what looks different looks right, and whether someone upgrading is told
enough. (Only what the release costs may still be open, when its size or speed was over a mark: the maintainer settles
that, not you.) A person can do it. Usually an agent does, on a schedule, on a computer with a real GPU and the engines
installed.

It takes 30 minutes to an hour. Don't run tests again that the workflows ran.

## Before you start

```sh
git fetch origin
python scripts/gauntlet.py review --take
```

If nothing waits, stop there. If something does, this makes the review yours for three hours, so that no other judges
the same release, and prints what to look at: the commit, its changelog, its commits, where the checks' files are, and
the claim to end it with. Leave `--take` out to only look.

Then check the commit out in a worktree of its own, and download the checks'
artifacts with the line it prints:

- `pictures`: pages that changed, before, after and where, on a computer and a phone. `changed.json` lists them, most
  changed first.
- `ruin-as-installed-Windows` and `-Linux`: the `ruin` command, as `cargo install ruin` will build it.
- `ruin-old-and-new-linux`: the last release's command and this one's.

Also read the run's summary: its tables say what grew, slowed down or stopped building. When the changelog says that
something costs more on purpose, open the link of its line in `scripts/careful/best.json` and see that the maintainer said
those words about that cost. If they didn't, that's a finding, and if you can't open it, say so in the verdict.

## What to do

What `review` lists as reviewed when it landed was tried by itself already. For those, do 2, 4, 7 and 8, and look at how
they work together: two of them on one page, the older samples with all of them in, a line of the changelog that another
change made untrue. The rest gets all of this:

1. **Try every line of the changelog.** Write a small page or program that uses what the line says, as someone who has
   just read it would, and look at the result. For a fix, make the thing it fixes and see that it's gone. A line that
   can't be tried as written is a finding.
2. **Look at every picture that changed.** For each, name the line of the changelog that explains it. A change that no
   line explains is either a mistake or a missing note. Look closest at what was right before: text that moved,
   wrapped otherwise or got blurry, edges, things that overlap or are cut off on the phone.
3. **Look for changes nobody was told of.** Go through the commits for what someone using Ruin would notice and no
   note mentions.
4. **Upgrade as the changelog says.** For each `Breaking:` line, take code that used the old way and follow the line.
   It must be enough, without reading Ruin's source.
5. **Read new public names once more.** They're hard to take back: what would someone guess this does, and is there
   already a word for it in Ruin or in CSS?
6. **Read the three riskiest changes closely**: the ones that touch live updates, caches, threads, input, or memory
   handed to C. Think of the case their tests don't have, and try it.
7. **Use what GitHub can't.** Only for what this release touches:
   - Drawing: open two or three pages with `ruin view` on the real GPU, and use them. On Windows, on Direct3D 12 and
     Vulkan.
   - The Unity, Unreal or Godot sample, when its code or the C API changed: build it, run its self-test, and look at
     it.
   - The [playground](https://azazel-labs.github.io/Ruin/playground/), when the web build or input changed, at a phone's size
     too.

   On a computer someone uses, keep windows off their screen, and never take their mouse or keyboard.
8. **Use Ruin from one language as someone who writes that language every day would.** Take one whose layer this release
   touches: Rust, C, C++, C#, Lua, Python, Swift, or an engine's plugin (Unreal, Unity, Godot, Bevy). When it touches none,
   take the next in that list after the one the last review names. Write a small real program in it, such as a shop whose
   list changes and whose button buys, and don't only read the wrapper. Does it feel made for that language?

   - Its own strings go in and come out, and so does a literal, with no lengths or encoding to think of.
   - Its own enums, its own casing, and its own way to say what failed.
   - Things are freed as that language frees them, and in any order.
   - Its own loops go over elements and events, and its closures, delegates or signals hear them.
   - No habit of C shows through: no prefix left on a name, no number where there's an enum, no pointer to carry along.

   Write down each line that had to be awkward, with the one that would feel right. That's for later, unless the name is
   new in this release (step 5): then say it now, as it's hard to take back once it's out. Name the language in the
   verdict.

**Do all of it, even after something that stops the release.** What the next one has to have fixed is then all in one
list, and when only words change until then, nobody has to look at the rest again.

## After a fix

A release that was stopped comes back with its fixes added and nothing else. `gauntlet.py review` then says so, with what
the last review said and which commits are new. Look at these things:

1. **What stopped the last one is gone**, tried the way it was found, and so are others of its kind: when a picture in a
   box vanished, try a canvas, and a box in a table cell. When an example was wrong, are the other examples right?
2. **What the fixes touch still works.** Read each one closely, as in step 6 above, and try the pages that use what it
   changed. Look at the pictures that changed since the last run.
3. **Each line of the changelog that changed is true.**
4. **Nothing was left undone** by the review before: its findings say what it looked at. When it stopped early, or you
   can't tell, do the whole review.

It takes a few minutes when only words changed, and 15 or so after a fix to the code.

## As a change lands

```sh
git fetch origin
python scripts/gauntlet.py review --landed --take
```

This lists what landed on main and nobody has reviewed. Look at each commit by itself, with main's newest checked out:

- **Its note is true.** Try it, as in step 1 above. Something that people would notice and no note says is a finding.
- **What it touched still works**, and what's beside it. Compare with the last release's `ruin`. For a change to live
  updates, change a live page and compare it with a fresh one.
- **It feels natural in each language it touches.** When it changes what someone calls from Rust, C, C++, C#, Lua, Python,
  Swift or an engine, write the few lines that use it as they would, as in step 8 above. What's awkward is a finding.
- **Read it closely** when it touches live updates, caches, threads, input, the network, files, or memory handed to C.
  Think of the case its tests don't have, and try it. What can someone else's page, file or request make it do?

Skip what only changes the film, the website or a sample's looks, unless something seems off. What [stops a
release](#what-stops-a-release) is a fail, with the commit that has the mistake. When there are several, write all of them
down and name the oldest. Anything else is for later.

## What stops a release

Only something that can be shown again:

- What worked in the last release and doesn't in this one, with a page or a program that shows it.
- A crash, a hang, lost data or a security hole that this release brings, or a hole it makes easier to reach.
- A breaking change that no note mentions, or whose note doesn't get someone through it.
- A changelog line that isn't true.

An opinion doesn't stop one, and neither does a mistake the last release had already. Write those down for later,
where such things are kept, and let the release go.

## Saying so

```sh
python scripts/gauntlet.py verdict pass "Tried all 7 lines, 12 pictures explained" --claim ID
python scripts/gauntlet.py verdict fail "A list's last row is cut off when it scrolls (it wasn't in 0.217.0)" --claim ID
```

This sets the commit's `Careful review` status, which anyone can read, and the release goes out or stops within a
minute or two. For a security hole say only `fail "Something needs fixing first"`, and tell the maintainers privately
([SECURITY.md](../SECURITY.md)). When it says the review isn't yours any more, say nothing: another has it.

After a `fail`, the fix is checked in like any other change, with a test that would have caught it. When a script could
have caught it, add it to `scripts/careful/` too: this review should only ever find new kinds of mistakes. When all that
stopped the release is fixed there, [say so](../RELEASING.md#when-a-check-fails), and it goes on with those fixes.
