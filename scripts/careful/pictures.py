#!/usr/bin/env python3
"""Draws the last release's pages with the last release's `ruin` and with this one, on a computer's screen and a phone's.

    python scripts/careful/pictures.py --old RUIN --new RUIN --old-tree CHECKOUT --out FOLDER [--only NAME] [--no-gpu]

Someone who upgrades keeps their page, so the page is the last release's both times: whatever differs, Ruin changed. What
differs isn't wrong by itself. The pictures side by side, before, after and where, go in --out for the careful review
(docs/careful-review.md), most changed first. It fails for what's never right: a page that no longer draws, that is
now empty, that has errors it didn't have, or that a phone's GPU draws unlike the CPU, as when the world map lost its
text at 3x (0.216.0). Pages that this release adds or changes are drawn too, by the new `ruin` alone.

`ruin` runs a sample's app, written in Rust, for the page in the checkout it was built from. Those are compared as well, each
with its own page and app, so CHECKOUT must be where RUIN --old was built, and this checkout where --new was.

Needs Pillow and numpy.
"""
import argparse, concurrent.futures, glob, json, os, shutil, subprocess, tempfile

import numpy as np
from PIL import Image, ImageDraw

import common

# (name, size, scale): a window, and a phone's screen, whose three device pixels to one of CSS's need the most room.
SCREENS = [("computer", "1280x800", 1), ("phone", "375x812", 3)]
# When in the page's animations: after what a page shows as it opens.
TIME = "3"
# The samples that `ruin` runs itself, by name.
SAMPLES = ["im.rs", "widgets.rs", "both.rs", "editor.rs", "gallery.rs", "table.rs", "hud.rs", "servers.rs"]
# A channel's difference that's more than rounding, and one that's plain to see.
ROUNDING, PLAIN = 4, 48
# The share of a phone's pixels that may plainly differ between the GPU and the CPU. Pages that are fine have 0.005% at most.
GPU_SHARE = 0.001


def run(ruin, args, cwd):
    """(whether it worked, what it said)."""
    try:
        done = subprocess.run([ruin, *args], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=300)
    except subprocess.TimeoutExpired:
        return False, "still going after five minutes"
    return done.returncode == 0, (done.stderr or done.stdout).decode("utf-8", "replace").strip()[-600:]


def draw(ruin, page, screen, out, tree, gpu=False):
    """`page` drawn by `ruin`: (the picture's path or None, what went wrong)."""
    _, size, scale = screen
    args = ["render", page, "-o", out, "--size", size, "--scale", str(scale), "--time", TIME] + ["--gpu"] * gpu
    worked, said = run(ruin, args, tree)
    return (out, "") if worked and os.path.exists(out) else (None, said)


def errors(ruin, page, tree):
    """The errors `ruin check` finds in `page`, as (code, message)."""
    done = subprocess.run([ruin, "check", "--json", page], cwd=tree, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=120)
    try:
        return {(d["code"], d["message"]) for d in json.loads(done.stdout) if d["severity"] == "error"}
    except ValueError:
        return {("crash", f"`ruin check` ended with {done.returncode} and no report")}


def read(path):
    return np.asarray(Image.open(path).convert("RGB")).astype(np.int16)


def difference(a, b):
    """Each pixel's largest channel difference over what the pictures share, and whether they're the same size."""
    h, w = min(a.shape[0], b.shape[0]), min(a.shape[1], b.shape[1])
    return np.abs(a[:h, :w] - b[:h, :w]).max(axis=2), a.shape == b.shape


def empty(picture):
    return bool((picture == picture[0, 0]).all())


def beside(old, new, diff, title, path):
    """Before, after and where they differ, side by side."""
    where = np.full((*diff.shape, 3), 255, np.uint8)
    where[diff > 0] = (255, 224, 160)
    where[diff > ROUNDING] = (255, 120, 40)
    where[diff > PLAIN] = (200, 0, 40)
    pictures = [Image.fromarray(p.astype(np.uint8)) for p in (old, new, where)]
    gap, top = 16, 28
    out = Image.new("RGB", (sum(p.width for p in pictures) + 2 * gap, max(p.height for p in pictures) + top), (40, 40, 40))
    x = 0
    for p, name in zip(pictures, ("before", "after", "where")):
        ImageDraw.Draw(out).text((x + 6, 8), f"{title}, {name}", fill=(255, 255, 255))
        out.paste(p, (x, top))
        x += p.width + gap
    out.save(path)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    for name in ("old", "new", "old-tree", "out"):
        ap.add_argument(f"--{name}", required=True)
    ap.add_argument("--only", help="only pages with this in their name")
    ap.add_argument("--no-gpu", action="store_true")
    args = ap.parse_args()
    old, new, tree, out = (os.path.abspath(p) for p in (args.old, args.new, args.old_tree, args.out))
    os.makedirs(out, exist_ok=True)
    report = common.Report("The last release's pages, before and after")

    def pages(root):
        found = (os.path.relpath(p, root).replace("\\", "/") for p in glob.glob(f"{root}/examples/*.html"))
        return sorted(p for p in found if not args.only or args.only in p)

    def text(root, page):
        with open(os.path.join(root, page), encoding="utf-8") as f:
            return f.read()

    kept = pages(tree) + [s for s in SAMPLES if not args.only or args.only in s]
    fresh = [p for p in pages(common.ROOT) if p not in kept or text(tree, p) != text(common.ROOT, p)]
    work = tempfile.mkdtemp(prefix="ruin-pictures-")
    # The last release's pages where neither runs their apps.
    still = f"{work}/still"
    shutil.copytree(f"{tree}/examples", f"{still}/examples")

    def compare(page, screen, app=False):
        """One page on one screen: (page, screen, share changed, share plainly changed, [what's wrong]). With `app`, as its
        app shows it, or None when it has none."""
        name = f"{os.path.basename(page).replace('.', '-')}-{screen[0]}{'-app' * app}"
        title = page + " with its app" * app
        old_root, new_root = (tree, common.ROOT) if app else (still, still)
        before, _ = draw(old, page, screen, f"{work}/{name}-old.png", old_root)
        if app:
            alone = draw(old, page, screen, f"{work}/{name}-alone.png", still)[0]
            if not before or not alone or np.array_equal(read(before), read(alone)) or not os.path.exists(f"{new_root}/{page}"):
                return None
        after, said = draw(new, page, screen, f"{work}/{name}-new.png", new_root)
        if after is None:
            return title, screen[0], 1, 1, [f"{title} doesn't draw on a {screen[0]}: {said}"] if before else []
        wrong = []
        b = read(after)
        if before is None:
            a = np.zeros_like(b)
        else:
            a = read(before)
            if empty(b) and not empty(a):
                wrong.append(f"{title} is empty on a {screen[0]}")
        diff, same_size = difference(a, b)
        share, plain = (diff > ROUNDING).mean(), (diff > PLAIN).mean()
        if share or not same_size:
            beside(a, b, diff, f"{title} on a {screen[0]}", f"{out}/{name}.png")
        if screen[0] == "phone" and not args.no_gpu and page.endswith(".html"):
            wrong += on_the_gpu(page, new_root, screen, name, b)
        return title, screen[0], share, plain, wrong

    def on_the_gpu(page, root, screen, name, cpu):
        gpu, said = draw(new, page, screen, f"{work}/{name}-gpu.png", root, gpu=True)
        if gpu is None:
            return [f"{page} doesn't draw on a phone's GPU: {said}"]
        g = read(gpu)
        diff, same_size = difference(cpu, g)
        share = (diff > PLAIN).mean()
        if share:
            print(f"{page}: {share:.4%} of a phone's pixels plainly differ between the CPU and the GPU", flush=True)
        if same_size and share <= GPU_SHARE:
            return []
        beside(cpu, g, diff, f"{page} by the CPU, then the GPU", f"{out}/{name}-cpu-and-gpu.png")
        return [f"{page} on a phone: {share:.2%} of what the GPU draws is plainly unlike the CPU's"]

    def bring(page, screen):
        """A page this release adds or changes: [what's wrong]."""
        name = f"{os.path.basename(page).replace('.', '-')}-{screen[0]}-now"
        drawn, said = draw(new, page, screen, f"{out}/{name}.png", common.ROOT)
        if drawn is None:
            return [f"{page} doesn't draw on a {screen[0]}: {said}"]
        picture = read(drawn)
        if empty(picture):
            return [f"{page} is empty on a {screen[0]}"]
        return on_the_gpu(page, common.ROOT, screen, name, picture) if screen[0] == "phone" and not args.no_gpu else []

    def complains(page):
        more = errors(new, page, still) - errors(old, page, still)
        return [f"{page} has an error it didn't have: {message} ({code})" for code, message in sorted(more)]

    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        compared = [pool.submit(compare, p, s) for p in kept for s in SCREENS]
        compared += [pool.submit(compare, p, s, app=True) for p in kept for s in SCREENS if p.endswith(".html")]
        brought = [pool.submit(bring, p, s) for p in fresh for s in SCREENS]
        complaints = [pool.submit(complains, p) for p in kept if p.endswith(".html")]
        rows = [r for r in (f.result() for f in compared) if r]
        wrong = [w for r in rows for w in r[4]] + [w for f in brought for w in f.result()]
        complaints = [w for f in complaints for w in f.result()]

    changed = sorted((r for r in rows if r[2]), key=lambda r: (-r[3], -r[2]))
    report.say(f"{len(kept)} pages of the last release on {len(SCREENS)} screens, alone and with their apps: {len(changed)} of {len(rows)} pictures changed. "
               "Before, after and where are in this run's `pictures` artifact.\n")
    if changed:
        report.table(["Page", "Screen", "Changed", "Plain to see"], [(p, s, f"{share:.2%}", f"{plain:.2%}") for p, s, share, plain, _ in changed])
    if fresh:
        report.say(f"New or edited in this release: {', '.join(fresh)}\n")
    for w in wrong:
        report.problem(w)
    for w in complaints:
        if common.allowed("pages"):
            report.say(f"- {w}. A note allows it")
        else:
            report.problem(w + ". Someone's page would have it too: fix it, or allow it in the note that explains it")
    with open(f"{out}/changed.json", "w", encoding="utf-8") as f:
        json.dump([{"page": p, "screen": s, "changed": float(a), "plain": float(b)} for p, s, a, b, _ in changed], f, indent=1)
    report.end()


if __name__ == "__main__":
    main()
