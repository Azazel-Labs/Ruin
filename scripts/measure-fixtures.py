"""Measures Ruin's own layout pages in headless Chrome, as Taffy measured its fixtures, for `ruin-conform`.

Usage: python scripts/measure-fixtures.py <group> <test> [<test> ...]

Each page is conform/taffy/test_fixtures/<group>/<test>.html, written like Taffy's (a `#test-root`, the base style
sheet). It's measured in the four variants, and its lines in conform/taffy/expected/<group>.txt are written (or
written again), with the page listed in conform/taffy/own.txt so that scripts/import-taffy-fixtures.py keeps it.
It needs Chrome, and opens no window.
"""
import html
import os
import pathlib
import re
import subprocess
import sys
import tempfile

CHROME = os.environ.get("CHROME", "C:/Program Files/Google/Chrome/Application/chrome.exe")
VARIANTS = [("border_box_ltr", "border-box ltr"), ("content_box_ltr", "content-box ltr"),
            ("border_box_rtl", "border-box rtl"), ("content_box_rtl", "content-box rtl")]
# Chrome's scrollbars take room, as many pixels as `ruin-conform` has Ruin keep for them.
BARS = "<style>::-webkit-scrollbar { width: 15px; height: 15px }</style>"
# Each element's border box from its offset parent's, its edges rounded, as `ruin-conform` measures.
PROBE = BARS + """<script>
addEventListener('load', async () => {
  await document.fonts.ready;
  const r = v => Math.round(v);
  const pos = e => getComputedStyle(e).position !== 'static';
  function box(e, parent) {
    const b = e.getBoundingClientRect();
    const rect = [r(b.left) - r(parent.left), r(b.top) - r(parent.top), r(b.right) - r(b.left), r(b.bottom) - r(b.top)];
    const off = pos(e) ? b : parent;
    const kids = [...e.children].map(c => box(c, off));
    return rect.join(',') + (kids.length ? '[' + kids.join(' ') + ']' : '');
  }
  const p = document.createElement('pre');
  p.id = 'probe-out';
  p.textContent = box(document.getElementById('test-root'), document.body.getBoundingClientRect());
  document.documentElement.append(p);
});
</script></body>"""


def measure(page, cls, profile):
    probed = page.with_name(f"{page.stem}.probe.html")
    text = page.read_text(encoding="utf-8")
    probed.write_text(text.replace("<body", f'<body class="{cls}"', 1).replace("</body>", PROBE), encoding="utf-8")
    try:
        r = subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--no-first-run", f"--user-data-dir={profile}",
                            "--window-size=800,600", "--allow-file-access-from-files", "--virtual-time-budget=3000",
                            "--dump-dom", probed.as_uri()],
                           capture_output=True, text=True, encoding="utf-8", timeout=60)
    finally:
        probed.unlink()
    m = re.search(r'<pre id="probe-out">(.*?)</pre>', r.stdout, re.S)
    if not m:
        raise SystemExit(f"{page.stem}: no answer from Chrome\n{r.stderr[:800]}")
    return html.unescape(m[1])


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    home = pathlib.Path(__file__).resolve().parent.parent / "conform" / "taffy"
    group, tests = sys.argv[1], sys.argv[2:]
    expected = home / "expected" / f"{group}.txt"
    lines = [l for l in expected.read_text(encoding="utf-8").splitlines() if l.split("__")[0] not in tests]
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        for test in tests:
            page = home / "test_fixtures" / group / f"{test}.html"
            for name, cls in VARIANTS:
                line = f"{test}__{name} 1 {measure(page, cls, profile)}"
                print(line)
                lines.append(line)
    expected.write_text("\n".join(sorted(lines)) + "\n", encoding="utf-8", newline="\n")
    own_list = home / "own.txt"
    own = set(own_list.read_text(encoding="utf-8").split()) if own_list.exists() else set()
    own |= {f"{group}/{t}" for t in tests}
    own_list.write_text("\n".join(sorted(own)) + "\n", encoding="utf-8", newline="\n")


main()
