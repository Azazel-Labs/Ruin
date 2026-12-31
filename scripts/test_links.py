"""Checks that every link from one of the repository's documents to a file, a folder or a heading in it leads there."""
import functools, os, re, subprocess, unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HERE = re.compile(r"https://(?:github\.com/Azazel-Labs/Ruin/(?:blob|tree|raw)|raw\.githubusercontent\.com/Azazel-Labs/Ruin)/main/")
# What browsers were seen to do, kept as it came.
LEFT_OUT = ("crates/ruin/src/document/tests/",)
# These become part of a document at the root: the changelog, and the README that a plugin comes with.
FROM_ROOT = ("changes/", "plugins/")


def anchors(text):
    """The names that GitHub gives a document's headings, and those it gives itself."""
    out = set(re.findall(r'(?:id|name)="([^"]+)"', text))
    for heading in re.findall(r"(?m)^#{1,6} +(.*?)#*$", re.sub(r"(?ms)^```.*?^```", "", text)):
        words = re.sub(r"<[^>]+>", "", re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", heading)).strip().lower()
        name = first = re.sub(r"[^\w\- ]", "", words).replace(" ", "-")
        again = 0
        while name in out:
            again += 1
            name = f"{first}-{again}"
        out.add(name)
    return out


def links(text):
    text = re.sub(r"`[^`\n]*`", "", re.sub(r"(?ms)^ *```.*?^ *```", "", text))
    return re.findall(r"\]\(([^)\s]+)\)", text) + re.findall(r'(?:src|href|srcset)="([^" ]+)', text)


def broken(file, text, named):
    """The links of `text`, in the document `file`, that lead nowhere. `named` gives another document's `anchors`."""
    out = []
    folder = "" if file.startswith(FROM_ROOT) and not file.endswith("/README.md") else os.path.dirname(file)
    for link in links(text):
        path, _, anchor = HERE.sub("/", link).partition("#")
        if re.match(r"[a-z]+:", path):
            continue
        path = os.path.normpath(path.lstrip("/") if path.startswith("/") else os.path.join(folder, path)) if path else file
        if not os.path.exists(os.path.join(ROOT, path)):
            out.append(f"{file}: {link} isn't there")
        elif anchor and path.endswith(".md") and anchor not in named(path.replace(os.sep, "/")):
            out.append(f"{file}: {link} has no such heading")
    return out


class Links(unittest.TestCase):
    def test_every_link_leads_somewhere(self):
        def read(file):
            with open(os.path.join(ROOT, file), encoding="utf-8") as f:
                return f.read()

        named = functools.cache(lambda file: anchors(read(file)))
        files = subprocess.run(["git", "-C", ROOT, "ls-files", "*.md"], check=True, stdout=subprocess.PIPE, encoding="utf-8").stdout.split()
        out = [b for file in files if not file.startswith(LEFT_OUT) for b in broken(file, read(file), named)]
        self.assertEqual(out, [], "\n" + "\n".join(out))

    def test_finds_what_leads_nowhere(self):
        text = "# One `thing`\n\n## Two\n\n## Two\n"
        for link, found in [("README.md", 0), ("gone.md", 1), ("#one-thing", 0), ("#two-1", 0), ("#two-2", 1), ("../README.md", 0),
                            ("https://github.com/Azazel-Labs/Ruin/blob/main/README.md", 0), ("https://github.com/Azazel-Labs/Ruin/tree/main/gone", 1),
                            ("https://example.com/#gone", 0), ("i18n/README.de.md#gone", 1)]:
            file = "docs/guide.md" if link.startswith(("..", "i18n")) else "README.md"
            self.assertEqual(len(broken(file, f"{text}\n[a]({link})\n", lambda path: anchors(text))), found, link)
        self.assertEqual(broken("README.md", "`[a](gone.md)`\n\n```md\n[a](gone.md)\n```\n", None), [])


if __name__ == "__main__":
    unittest.main()
