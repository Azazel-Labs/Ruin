#!/usr/bin/env python3
"""Gives `ruin` pages with mistakes in them, as people write them: each must be read to its end, and be told of.

    python scripts/careful/damage.py --old RUIN --new RUIN --out FOLDER [--each N]

It takes one character out of each example page at a time (a closing brace, a quote, the end of a tag, a semicolon) and cuts
pages off partway. `ruin check` must never crash or hang on one, unless the last release did too. A missing brace swallows
the rules after it, so that one must also get a diagnostic wherever the last release gave one for it: one it gives the page
without the mistake too, as for a property it doesn't know yet, doesn't count. The pages that went wrong are left in --out.
"""
import argparse, concurrent.futures, glob, json, os, random, re, shutil, subprocess

import common


def places(text, each):
    """The mistakes to make in `text`, as (what, the text with it). The same ones every time."""
    pick = random.Random(len(text))
    out = []
    styles = [m.span(1) for m in re.finditer(r"<style[^>]*>(.*?)</style>", text, re.S)]
    in_style = lambda at: any(a <= at < b for a, b in styles)
    for what, found in [
        ("brace", [m.start() for m in re.finditer("}", text) if in_style(m.start())]),
        ("semicolon", [m.start() for m in re.finditer(";", text) if in_style(m.start())]),
        ("quote", [m.start() for m in re.finditer('"', text)]),
        ("tag end", [m.start() for m in re.finditer(">", text) if not in_style(m.start())]),
    ]:
        for at in sorted(pick.sample(found, min(each, len(found)))):
            out.append((what, text[:at] + text[at + 1:]))
    for _ in range(each):
        out.append(("end", text[:pick.randrange(len(text))]))
    return out


def check(ruin, path):
    """(What went wrong or None, how many diagnostics)."""
    try:
        done = subprocess.run([ruin, "check", "--json", path], stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=60)
    except subprocess.TimeoutExpired:
        return "is still going after a minute", 0
    if done.returncode not in (0, 1):
        # Without the thread's number and the advice after it, so that one crash says the same on each page.
        said = re.sub(r"thread '\w+' \(\d+\) ", "", done.stderr.decode("utf-8", "replace")).split("note: run with")[0]
        return f"ends with {done.returncode}: {' '.join(said.split())[-300:]}", 0
    try:
        return None, len(json.loads(done.stdout))
    except ValueError:
        return "writes a report that isn't JSON", 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--old", required=True)
    ap.add_argument("--new", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--each", type=int, default=12, help="mistakes of each kind in each page")
    args = ap.parse_args()
    old, new = os.path.abspath(args.old), os.path.abspath(args.new)
    report = common.Report("Pages with mistakes in them")
    os.makedirs(args.out, exist_ok=True)

    def one(page, i, what, text):
        # Beside the page's own files, so what it links to is still found.
        path = os.path.join(os.path.dirname(page), f".damaged-{os.path.basename(page)[:-5]}-{i}.html")
        with open(path, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        try:
            wrong, said = check(new, path)
            quiet = before = None
            if wrong is None and what == "brace" and not said:
                before, had = check(old, path)
                quiet = before is None and had > check(old, page)[1]
            elif wrong:
                before = check(old, path)[0]
            if wrong or quiet:
                shutil.copy(path, os.path.join(args.out, os.path.basename(path)[1:]))
        finally:
            os.remove(path)
        return page, i, what, wrong, said, quiet, before

    clean = [p for p in sorted(glob.glob(f"{common.ROOT}/examples/*.html"))]
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        jobs = []
        for page in clean:
            with open(page, encoding="utf-8", newline="") as f:
                text = f.read()
            jobs += [pool.submit(one, page, i, what, damaged) for i, (what, damaged) in enumerate(places(text, args.each))]
        results = [j.result() for j in jobs]

    rows = []
    for kind in ("brace", "semicolon", "quote", "tag end", "end"):
        of = [r for r in results if r[2] == kind]
        rows.append((f"Missing {kind}" if kind != "end" else "Cut off partway", len(of), sum(r[4] > 0 for r in of)))
    report.table(["Mistake", "Pages tried", "Told of"], rows)
    silent = [r for r in results if r[2] == "brace" and r[3] is None and not r[4]]
    if silent:
        report.say(f"Missing braces nothing was said of: {', '.join(sorted({os.path.basename(r[0]) for r in silent}))}\n")
    # {what went wrong: [(the page, whether the last release did the same)]}
    found = {}
    for page, i, what, wrong, _, quiet, before in results:
        if wrong or quiet:
            say = f"`ruin check` {wrong}" if wrong else "A missing brace gets no diagnostic, and did in the last release"
            found.setdefault(say, []).append((f"damaged-{os.path.basename(page)[:-5]}-{i}.html ({what})", bool(before)))
    for say, pages in found.items():
        text = f"{say}, on {len(pages)} pages, such as {', '.join(p for p, _ in pages[:3])}"
        if all(old_too for _, old_too in pages):
            report.say(f"- {text}. The last release did too")
        else:
            report.problem(text)
    report.end()


if __name__ == "__main__":
    main()
