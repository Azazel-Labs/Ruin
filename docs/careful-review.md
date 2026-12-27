# The careful review

The last thing between a commit and a release ([RELEASING.md](../RELEASING.md)). By now every test has passed, and so
have the [careful checks](../.github/workflows/careful.yml). What's left is what a script can't judge: whether the
change does what its note says, whether what looks different looks right, and whether someone upgrading is told
enough. A person can do it. Usually an agent does, on a schedule, on a computer with a real GPU and the engines
installed.

It takes 15 to 45 minutes. Don't run tests again that the workflows ran.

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

Also read the run's summary: its tables say what grew, slowed down or stopped building, and which notes allowed it.

## What to do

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
   - The [playground](https://azazel-labs.github.io/Ruin/), when the web build or input changed, at a phone's size
     too.

   On a computer someone uses, keep windows off their screen, and never take their mouse or keyboard.

**Do all of it, even after something that stops the release.** What the next one has to have fixed is then all in one
list, and when only words change until then, nobody has to look at the rest again.

## When only words changed

After a fix to the changelog alone, the code is the same as in a release that was reviewed. `gauntlet.py review` then
says so, with what that review said and all that changed since. Look at three things:

1. **What stopped the last one is gone**, tried the way it was found.
2. **Each line that changed is true**, tried as in step 1 above. The same for others of its kind: when an example was
   wrong, are the changelog's other examples right?
3. **Nothing was left undone** by the review before: its findings say what it looked at. When it stopped early, or you
   can't tell, do the whole review.

It takes a few minutes.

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

After a `fail`, the fix goes to main like any other change, with a test that would have caught it. When a script could
have caught it, add it to `scripts/careful/` too: this review should only ever find new kinds of mistakes. The next
release starts from there by itself, under the same version.
