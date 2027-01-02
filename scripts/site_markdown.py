"""Markdown as Ruin's docs use it, made into HTML for the site (scripts/site_docs.py). Its headings get GitHub's ids, as links use those.

What it doesn't know stops it with `Wrong`, rather than reach the page as it's written: test_site_docs.py makes a page of every
doc in CI, so that's found with the change that first uses it.
"""
import html
import re

# What stands out in a program: comments and texts first, as a word in one isn't a keyword.
TEXT = r"(?P<s>\"(?:\\.|[^\"\\\n])*\")"
C_LIKE = r"(?P<c>//[^\n]*|/\*[\s\S]*?\*/)|" + TEXT


def keywords(*all_of):
    return rf"(?P<k>(?<![\w.-])(?:{'|'.join(all_of)})(?![\w-]))"


HASH = r"(?P<c>(?:(?<=\s)|^)\#[^\n]*)"
C = keywords("const", "if", "else", "for", "while", "do", "return", "struct", "typedef", "enum", "static", "void", "switch", "case", "break", "sizeof", "NULL",
          "true", "false", "bool", "int", "float", "char", "double", "auto", "using", "namespace", "class", "public", "private", "new", "delete", "nullptr", "this")  # fmt: skip
CODE = {
    "rust": rf"(?P<c>//[^\n]*)|(?P<s>r#\"[\s\S]*?\"#|\"(?:\\.|[^\"\\])*\")|(?P<k>#!?\[[^\]]*\])|"
    + keywords("use", "fn", "let", "mut", "move", "for", "in", "if", "else", "struct", "enum", "impl", "trait", "self", "Self", "Some", "None", "Ok", "Err", "pub", "match",
            "return", "while", "loop", "break", "const", "static", "type", "where", "dyn", "as", "ref", "mod", "crate", "async", "await", "true", "false").replace("k>", "k2>"),  # fmt: skip
    "html": r"(?P<c><!--[\s\S]*?-->|\{\{[^}]*\}\})|(?P<s>\"[^\"]*\")|(?P<k></?[a-z][\w-]*|/?>)",
    "css": r"(?P<c>/\*[\s\S]*?\*/)|(?P<s>\"[^\"\n]*\")|(?P<k>@[\w-]+|(?<![\w-])--[\w-]+)",
    "c": rf"{C_LIKE}|(?P<k2>(?m:^)[ ]*\#\w+)|{C}",
    "csharp": C_LIKE + "|" + keywords("using", "var", "new", "public", "private", "static", "void", "class", "struct", "if", "else", "foreach", "for", "in", "while", "return", "null",
                                   "true", "false", "out", "ref", "string", "int", "float", "bool", "double", "ulong", "this", "override", "readonly", "is", "not", "await", "async"),
    "swift": C_LIKE + "|" + keywords("import", "let", "var", "func", "if", "else", "for", "in", "while", "return", "try", "guard", "class", "struct", "nil", "true", "false", "self", "init", "do", "catch"),
    "js": rf"{C_LIKE}|(?P<s2>'[^'\n]*'|`[^`]*`)|"
    + keywords("const", "let", "var", "function", "if", "else", "for", "of", "in", "while", "return", "new", "import", "from", "export", "await", "async", "null", "true", "false", "this", "class"),
    "json": TEXT + "|" + keywords("true", "false", "null"),
    "lua": rf"(?P<c>--[^\n]*)|{TEXT}|(?P<s2>'[^'\n]*'|\[\[[\s\S]*?\]\])|"
    + keywords("local", "function", "end", "if", "then", "else", "elseif", "for", "in", "do", "while", "return", "nil", "true", "false", "not", "and", "or"),
    "python": rf"(?P<s2>\"\"\"[\s\S]*?\"\"\")|{HASH}|{TEXT}|"
    + keywords("import", "from", "def", "class", "if", "elif", "else", "for", "in", "while", "return", "with", "as", "not", "and", "or", "None", "True", "False", "self", "lambda", "try", "except", "yield", "async", "await"),
    "toml": rf"{HASH}|{TEXT}|(?P<k>(?m:^)\[+[^\]\n]*\]+)",
    "sh": HASH,
    "cmake": rf"{HASH}|{TEXT}|(?P<k>(?m:^)\w+(?=\())",
    "ftl": r"(?P<c>(?m:^)\#[^\n]*)|(?P<s>\{[^{}]*\})|(?P<k>(?m:^)-?[\w-]+(?= =))",
    # Without colors: a drawing in letters, what a program prints, or how a command is used.
    "text": None,
    "": None,
}  # fmt: skip
CODE |= {"cpp": CODE["c"], "xml": CODE["html"]}
# The elements a document may have. Another name in angle brackets is something to fill in.
TAGS = "a|b|br|code|details|div|em|h[1-6]|hr|i|img|kbd|li|ol|p|picture|pre|s|source|span|strong|sub|summary|sup|table|td|th|tr|u|ul|video"
ITEM = re.compile(r"([-*+]|\d{1,9}[.)])( +)(?=\S)")
FENCE = re.compile(r"(```+)([^`]*)$")
# A line that ends a paragraph without a blank one before it. A numbered list only does when it starts at 1, as a year can start a line.
ENDS = re.compile(r"```|#{1,6} |[-*+] +\S|1[.)] +\S|>|<!--")


class Wrong(Exception):
    """Something in a document that this can't turn into a page."""


def plain(text):
    """The words of some HTML."""
    return html.unescape(re.sub(r"<[^>]+>", "", text))


def slug(text, taken):
    """The name GitHub gives a heading, which links use."""
    name = first = re.sub(r"[^\w\- ]", "", text.strip().lower()).replace(" ", "-")
    again = 0
    while name in taken:
        again += 1
        name = f"{first}-{again}"
    taken.add(name)
    return name


def code(text, language):
    """A program, with its comments, texts and keywords marked."""
    if language not in CODE:
        raise Wrong(f"a block of code in {language!r}, which scripts/site_markdown.py has no colors for")
    out, at = "", 0
    for m in re.finditer(CODE[language], text) if CODE[language] else ():
        out += f"{html.escape(text[at:m.start()], quote=False)}<i class={m.lastgroup[0]}>{html.escape(m[0], quote=False)}</i>"
        at = m.end()
    return out + html.escape(text[at:], quote=False)


class Markdown:
    """A document in parts, in `parts`: ("heading", level, id, html), ("html", html), or ("topics", [(html of its name, html of the rest)]) for
    a list whose items are long and each start with their subject in bold.

    `link` and `picture` say what goes in the page for an address in the document. `names` has every id that a link can lead to."""

    def __init__(self, path, text, link, picture):
        self.path, self.link, self.picture, self.names = path, link, picture, set()
        self.parts = []
        try:
            self.blocks(text.expandtabs(4).split("\n"), self.parts)
        except Wrong as e:
            raise Wrong(f"{path}: {e}") from None

    # Words in a line.

    def words(self, text):
        """A paragraph's text: `code`, **bold**, *emphasis*, [links](to), pictures and escapes."""
        text, kept = re.sub(r"[ ]*\n[ ]*", " ", text.strip()), []

        def keep(made):
            kept.append(made)
            return f"\0{len(kept) - 1}\0"

        def back(made):
            while "\0" in made:
                made = re.sub(r"\0(\d+)\0", lambda m: kept[int(m[1])], made)
            return made

        def a_code(m):
            inside = m[2]
            if inside[0] == inside[-1] == " " and inside.strip():
                inside = inside[1:-1]
            return keep(f"<code>{html.escape(inside, quote=False)}</code>")

        def a_link(m):
            to = self.link(html.unescape(m[2]))
            return keep(f'<a href="{html.escape(to)}">') + m[1] + keep("</a>")

        # Code is put away first, as what looks like a link or bold in it isn't one.
        text = re.sub(r"\\`", lambda m: keep("`"), text)
        text = re.sub(r"(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)", a_code, text)
        text = re.sub(r"\\([!-/:-@\[-`{-~])", lambda m: keep(html.escape(m[1], quote=False)), text)
        text = re.sub(r"<!--.*?-->", "", text)
        text = re.sub(r'<a id="([\w-]+)"></a>', lambda m: self.names.add(m[1]) or keep(f'<a id="{m[1]}"></a>'), text)
        text = re.sub(r"<img [^>]*>", lambda m: keep(self.image(m[0])), text)
        text = re.sub(r"<(https?://[^>\s]+)>", r"\1", text)
        # A name that no element of HTML has, as `<name>`, is one to fill in: it shows as it's written, which GitHub leaves out.
        if left := re.search(rf"<!|</?({TAGS})\b[^>]*>", text):
            raise Wrong(f"{left[0]!r}, which scripts/site_markdown.py doesn't know, in {text[:60]!r}")
        text = html.escape(text, quote=False)
        text = re.sub(r"!\[([^\]]*)\]\(([^)\s]+)\)", lambda m: keep(self.image(f'<img src="{m[2]}" alt="{back(m[1])}">')), text)
        text = re.sub(r"\[([^\[\]]+)\]\(([^)\s]+)\)", a_link, text)
        text = re.sub(r"(?<![\w\0/\"=])https?://[^\s<\0]*[\w/]", lambda m: keep(f'<a href="{m[0]}">{m[0]}</a>'), text)
        text = re.sub(r"\*\*(?=\S)(.+?)(?<=\S)\*\*", r"<b>\1</b>", text)
        text = re.sub(r"(?<![\w*])\*(?=[^\s*])([^*]+?)(?<=\S)\*(?![\w*])", r"<em>\1</em>", text)
        text = re.sub(r"(?<!\w)_(?=[^\s_])([^_]+?)(?<=\S)_(?!\w)", r"<em>\1</em>", text)
        if left := re.search(r"\*\*|\]\(|\]\[|~~", text):
            raise Wrong(f"{left[0]!r} that's left over in {back(text)[:80]!r}")
        return back(text)

    def image(self, tag):
        attributes = dict(re.findall(r'([\w-]+)="([^"]*)"', tag))
        if not {"src", "alt"} <= set(attributes) or set(attributes) - {"src", "alt", "width"}:
            raise Wrong(f"a picture needs src and alt, may have width, and nothing else: {tag}")
        width = f' width="{attributes["width"]}"' if attributes.get("width", "100%") != "100%" else ""
        return f'<img src="{html.escape(self.picture(attributes["src"]))}"{width} alt="{attributes["alt"]}" loading="lazy">'

    # Blocks of lines.

    def blocks(self, lines, out):
        """Puts the parts that some lines make in `out`. A list's items are such lines too, without their indent."""
        at = 0
        while at < len(lines):
            line = lines[at]
            if not line.strip():
                at += 1
            elif line.startswith("<!--"):
                while "-->" not in lines[at]:
                    at += 1
                at += 1
            elif m := FENCE.match(line):
                at = self.fence(lines, at, m, out)
            elif m := re.match(r"(#{1,6}) +(.+?)(?: +#+)? *$", line):
                title = self.words(m[2])
                out.append(("heading", len(m[1]), slug(plain(title), self.names), title))
                at += 1
            elif ITEM.match(line):
                at = self.list(lines, at, out)
            elif line.startswith("|") and at + 1 < len(lines) and re.fullmatch(r"[|\-: ]+", lines[at + 1]) and "-" in lines[at + 1]:
                at = self.table(lines, at, out)
            elif line.startswith(">"):
                inside, end = [], at
                while end < len(lines) and lines[end].startswith(">"):
                    inside.append(re.sub(r"^> ?", "", lines[end]))
                    end += 1
                out.append(("html", f"<blockquote>\n{self.inner(inside)}\n</blockquote>"))
                at = end
            elif re.match(r" {4}|(=+|---+|\*\*\*+)$|\[[^\]]+\]: ", line):
                raise Wrong(f"{line!r}, which scripts/site_markdown.py doesn't know")
            else:
                end = at + 1
                # A line such as `* 20px)` in the middle of some code isn't a list, though GitHub has it so.
                while end < len(lines) and lines[end].strip() and (not ENDS.match(lines[end]) or "\n".join(lines[at:end]).count("`") % 2):
                    end += 1
                made = self.words("\n".join(lines[at:end]))
                if re.fullmatch(r'<a id="[\w-]+"></a>|(<img [^>]*>\s*)+', made):
                    out.append(("html", made))
                elif made:
                    out.append(("html", f"<p>{made}</p>"))
                at = end

    def inner(self, lines):
        parts = []
        self.blocks(lines, parts)
        return "\n".join(whole(part) for part in parts)

    def fence(self, lines, at, m, out):
        end = at + 1
        while end < len(lines) and lines[end].rstrip() != m[1]:
            end += 1
        if end == len(lines):
            raise Wrong(f"a block of code with no end: {lines[at]!r}")
        language = m[2].strip().split(",")[0]
        text = "".join(line + "\n" for line in lines[at + 1 : end])
        out.append(("html", f'<div class="code"><pre tabindex="0"><code>{code(text, language)}</code></pre></div>'))
        return end + 1

    def list(self, lines, at, out):
        first = ITEM.match(lines[at])
        ordered, items, loose = first[1][-1] in ".)", [], False
        while at < len(lines) and (m := ITEM.match(lines[at])) and (m[1][-1] in ".)") == ordered:
            indent = len(m[0])
            item = [lines[at][indent:]]
            at += 1
            while at < len(lines):
                line = lines[at]
                if not line.strip():
                    # What's after a blank line is the item's only when it's indented as the item is.
                    then = next((n for n in lines[at:] if n.strip()), "")
                    if not then.startswith(" " * indent):
                        break
                    item.append("")
                elif line.startswith(" " * indent):
                    item.append(line[indent:])
                elif item[-1] and not ENDS.match(line.lstrip()) and not ITEM.match(line):
                    item.append(line.lstrip())
                else:
                    break
                at += 1
            items.append(item)
            blank = at
            while blank < len(lines) and not lines[blank].strip():
                blank += 1
            if blank > at and blank < len(lines) and (m := ITEM.match(lines[blank])) and (m[1][-1] in ".)") == ordered:
                loose, at = True, blank
        made = [self.inner(item) for item in items]
        named = [re.match(r"<p>(<b>(?:(?!</b>).)+</b>)[:.,]?\s*", one) for one in made]
        # A list of long items by subject, which is easier to find something in as titles with text. One without a subject goes on
        # from the one before it.
        if out is self.parts and not ordered and len(items) > 2 and named[0] and sum(map(bool, named)) > 0.9 * len(items) and sum(map(len, made)) > 500 * len(items):
            topics = []
            for m, one in zip(named, made):
                if m:
                    topics.append((m[1][3:-4].rstrip(":."), capital("<p>" + one[m.end():])))
                else:
                    topics[-1] = topics[-1][0], topics[-1][1] + "\n" + one
            out.append(("topics", topics))
            return at
        if not loose:
            made = [re.sub(r"^<p>(.*?)</p>", r"\1", one, count=1, flags=re.S) for one in made]
        start = f' start="{int(first[1][:-1])}"' if ordered and first[1][:-1] != "1" else ""
        tag = "ol" if ordered else "ul"
        out.append(("html", f"<{tag}{start}>\n" + "\n".join(f"<li>{one}</li>" for one in made) + f"\n</{tag}>"))
        return at

    def table(self, lines, at, out):
        end = at
        while end < len(lines) and lines[end].startswith("|"):
            end += 1
        rows = [[self.words(cell.replace(r"\|", "|")) for cell in re.split(r"(?<!\\)\|", re.sub(r"^\||(?<!\\)\|\s*$", "", line))]
                for i, line in enumerate(lines[at:end]) if i != 1]  # fmt: skip
        if len({len(row) for row in rows}) != 1:
            raise Wrong(f"the rows of a table differ in length: {lines[at]!r}")
        row = lambda cells, tag: "<tr>" + "".join(f"<{tag}>{cell}</{tag}>" for cell in cells) + "</tr>"
        body = "\n".join(row(cells, "td") for cells in rows[1:])
        out.append(("html", f'<div class="table" tabindex="0"><table>\n<thead>{row(rows[0], "th")}</thead>\n<tbody>\n{body}\n</tbody>\n</table></div>'))
        return end


def capital(made):
    """Some HTML with its first letter a capital, as what was before it became a title. Not when it starts with code, a link or a file."""
    return re.sub(r"^<p>([a-z])(?![\w:.-]*[/_.:]\w)", lambda m: f"<p>{m[1].upper()}", made)


def subjects(parts):
    """The parts, where the paragraphs of a long section each start with what they're about in bold: that's their titles then."""
    out, at = [], 0
    while at < len(parts):
        end = at + 1
        while end < len(parts) and parts[end][0] != "heading":
            end += 1
        section = parts[at:end]
        named = [part[0] == "html" and re.match(r"<p><b>((?:(?!</b>).)+)[.:]</b>\s*(?=\S)(?!</p>)", part[1], re.S) for part in section]
        if sum(map(bool, named)) > 3 and sum(len(part[1]) for part in section if part[0] == "html") > 500 * sum(map(bool, named)):
            section = [("topics", [(m[1], capital("<p>" + part[1][m.end():]))]) if m else part for m, part in zip(named, section)]
        out += section
        at = end
    return out


def whole(part, level=0):
    """A part's HTML, its heading `level` levels up."""
    if part[0] == "heading":
        tag = f"h{max(part[1] - level, 1)}"
        return f'<{tag} id="{part[2]}"><a href="#{part[2]}">{part[3]}</a></{tag}>'
    if part[0] == "topics":
        return "\n".join(f"<p><b>{title}</b></p>\n{body}" for title, body in part[1])
    return part[1]
