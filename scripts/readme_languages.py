#!/usr/bin/env python3
"""Keeps the README's translations (docs/i18n/README.<language>.md) in step with README.md.

    python scripts/readme_languages.py                    # say what each language still lacks
    python scripts/readme_languages.py update             # write what needs no translating, and say what does
    python scripts/readme_languages.py todo ja            # print the pieces to translate, numbered
    python scripts/readme_languages.py fill ja pieces.txt # write the page again with them
    python scripts/readme_languages.py links              # write the list of languages into README.md

README.md is cut into pieces: a heading, a paragraph, an item of a list, a cell of a table, the words under a picture.
A page has the same pieces in the same order, and everything between them (code, pictures, addresses, the tables
themselves) is copied from README.md. So a page is an ordinary file that anyone can correct by hand, and an update asks
only for the pieces whose English is new. Each page names the README.md it was made from, by git's hash of it, and the
old README is read from git's history to tell which English goes with which translation. A piece is new when its English
isn't, letter for letter, in that old README: nobody judges what changed, and `fill` takes nothing but new pieces.

Changing README.md breaks nothing: until someone runs an update, a page is the whole README as it was on its date.

In a piece, `[words](2)` is a link and `{3}` a link whose words stay as they are, such as a file's name: keep the numbers,
in whatever order the sentence needs. Keep what's in backticks as it is. The answers go in a file as `todo` prints them:
a line with @ and the piece's number, then the translation on the lines after it.

`todo --alt` prints the descriptions of the pictures too, which stay in English until they're translated.
"""
import argparse, datetime, os, re, subprocess, sys, unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
README = "README.md"
FOLDER = "docs/i18n"
ISSUES = "https://github.com/Azazel-Labs/Ruin/issues"

# Each language's own name, the word on a clip's link to the playground, and the note at the top of its page: {date} is
# when it was brought up to date, {readme} and {issues} are links.
LANGUAGES = {
    "zh-Hans": ("简体中文", "在线体验",
                "本页由机器翻译自 {date} 的[英文 README]({readme})。如有出入，以英文版为准。发现错误？[请告诉我们]({issues})，或直接修改本页。"),
    "zh-Hant": ("繁體中文", "線上體驗",
                "本頁由機器翻譯自 {date} 的[英文 README]({readme})。如有出入，以英文版為準。發現錯誤？[請告訴我們]({issues})，或直接修改本頁。"),
    "ja": ("日本語", "ライブ",
           "このページは {date} 時点の[英語版 README]({readme}) を機械翻訳したものです。内容が異なる場合は英語版が正しいものとします。誤りを見つけたら[お知らせください]({issues})。このページを直接直していただいてもかまいません。"),
    "ko": ("한국어", "라이브",
           "이 페이지는 {date} 자 [영어 README]({readme})를 기계 번역한 것입니다. 내용이 다르면 영어판이 맞습니다. 틀린 곳을 찾으셨나요? [알려 주시거나]({issues}) 이 페이지를 직접 고쳐 주세요."),
    "es": ("Español", "en vivo",
           "Esta página es una traducción automática del [README en inglés]({readme}) del {date}. Si difieren, vale el inglés. ¿Ves un error? [Avísanos]({issues}) o corrige esta página."),
    "pt-BR": ("Português (Brasil)", "ao vivo",
              "Esta página é uma tradução automática do [README em inglês]({readme}) de {date}. Se houver diferença, vale o inglês. Achou um erro? [Avise a gente]({issues}) ou corrija esta página."),
    "fr": ("Français", "en direct",
           "Cette page est une traduction automatique du [README anglais]({readme}) du {date}. En cas de différence, c’est l’anglais qui fait foi. Une erreur ? [Signalez-la]({issues}) ou corrigez cette page."),
    "de": ("Deutsch", "live",
           "Diese Seite ist eine maschinelle Übersetzung der [englischen README]({readme}) vom {date}. Bei Abweichungen gilt die englische. Fehler gefunden? [Sag uns Bescheid]({issues}) oder korrigiere diese Seite."),
    "it": ("Italiano", "dal vivo",
           "Questa pagina è una traduzione automatica del [README inglese]({readme}) del {date}. In caso di differenze vale l’inglese. Hai trovato un errore? [Segnalacelo]({issues}) o correggi questa pagina."),
    "pl": ("Polski", "na żywo",
           "Ta strona to tłumaczenie maszynowe [angielskiego README]({readme}) z {date}. W razie różnic obowiązuje wersja angielska. Widzisz błąd? [Daj nam znać]({issues}) albo popraw tę stronę."),
    "ru": ("Русский", "вживую",
           "Эта страница — машинный перевод [английского README]({readme}) от {date}. При расхождениях верна английская версия. Нашли ошибку? [Сообщите нам]({issues}) или исправьте эту страницу."),
    "tr": ("Türkçe", "canlı",
           "Bu sayfa, [İngilizce README]({readme}) dosyasının {date} tarihli hâlinin makine çevirisidir. Farklılık varsa İngilizcesi geçerlidir. Hata mı gördünüz? [Bize bildirin]({issues}) ya da bu sayfayı düzeltin."),
    "ar": ("العربية", "مباشر",
           "هذه الصفحة ترجمة آلية لملف [README الإنجليزي]({readme}) بتاريخ <span dir=\"ltr\">{date}</span>. عند الاختلاف، النص الإنجليزي هو الصحيح. وجدت خطأ؟ [أخبرنا]({issues}) أو صحّح هذه الصفحة."),
    "hi": ("हिन्दी", "लाइव",
           "यह पेज {date} के [अंग्रेज़ी README]({readme}) का मशीनी अनुवाद है। फ़र्क हो तो अंग्रेज़ी वाला सही माना जाए। कोई ग़लती दिखी? [हमें बताएँ]({issues}) या इस पेज को ख़ुद सुधार दें।"),
    "bn": ("বাংলা", "লাইভ",
           "এই পাতাটি {date} তারিখের [ইংরেজি README]({readme})-এর যান্ত্রিক অনুবাদ। কোথাও না মিললে ইংরেজিটাই ঠিক বলে ধরতে হবে। ভুল চোখে পড়েছে? [আমাদের জানান]({issues}), কিংবা এই পাতাটি নিজেই শুধরে দিন।"),
    "ta": ("தமிழ்", "நேரலை",
           "இந்தப் பக்கம் {date} தேதியிட்ட [ஆங்கில README]({readme})-இன் இயந்திர மொழிபெயர்ப்பு. வேறுபாடு இருந்தால் ஆங்கிலப் பதிப்பே சரியானது. பிழை ஏதும் கண்டீர்களா? [எங்களுக்குத் தெரிவியுங்கள்]({issues}) அல்லது இந்தப் பக்கத்தை நீங்களே திருத்துங்கள்."),
    "ur": ("اردو", "لائیو",
           "یہ صفحہ <span dir=\"ltr\">{date}</span> کی [انگریزی README]({readme}) کا مشینی ترجمہ ہے۔ فرق ہو تو انگریزی متن درست مانا جائے۔ کوئی غلطی نظر آئی؟ [ہمیں بتائیں]({issues}) یا اس صفحے کو خود درست کر دیں۔"),
    "id": ("Bahasa Indonesia", "langsung",
           "Halaman ini adalah terjemahan mesin dari [README berbahasa Inggris]({readme}) tanggal {date}. Jika berbeda, versi bahasa Inggris yang benar. Menemukan kesalahan? [Beri tahu kami]({issues}) atau perbaiki halaman ini."),
    "vi": ("Tiếng Việt", "chạy thử",
           "Trang này được dịch máy từ [README tiếng Anh]({readme}) ngày {date}. Nếu có khác biệt, bản tiếng Anh là đúng. Thấy lỗi? [Hãy báo cho chúng tôi]({issues}) hoặc sửa trực tiếp trang này."),
    "af": ("Afrikaans", "probeer",
           "Hierdie bladsy is 'n masjienvertaling van die [Engelse README]({readme}) van {date}. As hulle verskil, geld die Engels. Sien jy 'n fout? [Laat weet ons]({issues}) of maak hierdie bladsy self reg."),
    "am": ("አማርኛ", "በቀጥታ",
           "ይህ ገጽ በ{date} ከነበረው [የእንግሊዝኛ README]({readme}) በማሽን የተተረጎመ ነው። ልዩነት ካለ ትክክለኛው የእንግሊዝኛው ነው። ስህተት አገኛችሁ? [አሳውቁን]({issues}) ወይም ይህን ገጽ ራሳችሁ አርሙት።"),
}
RIGHT_TO_LEFT = {"ar", "ur"}
LTR = '<span dir="ltr">'
RLM = "\u200f"  # Unicode's right-to-left mark, which shows as nothing.

LIVE = "▶ live"
FILM = "https://azazel-labs.github.io/Ruin/film/"  # It takes a language in its address, by the pages' own codes.
FROM = re.compile(r"<!-- From README\.md ([0-9a-f]{40}), (\d{4}-\d\d-\d\d)\. ")
# The lines a page has and README.md doesn't, and the list of languages, which both have.
OWN = re.compile(r'<a id="[^"]*"></a>\n\n|<div dir="(?:rtl|ltr)">\n\n|\n\n</div>(?=\n|$)')
NAMES = re.compile(r"<!-- languages -->\n.*?\n<!-- /languages -->\n\n?", re.S)
TAGS = r"(?:<!--.*?-->|</?(?:table|tr|td|p|br|img|picture|source|sub|h3)\b[^>]*>|<a\b[^>]*>(?:<picture>.*?</picture>|<img\b[^>]*>)</a>|·|\s)"
LEAD, TAIL = re.compile(TAGS + "*"), re.compile(TAGS + r"*\Z")
WORD = re.compile(r"[^\W\d_]")
# What reads the same in every language, when it's all there is: names, and times.
SAME = re.compile(r"(?:\*\*|<b>)?(?:[\d.,]+ [µm]?s|Ruin|Dear ImGui|egui|Windows|macOS|Linux|Unreal Engine|Unity|Godot|Bevy|Lumina"
                  r"|Playdate|Nintendo 3DS|PS Vita|Sony PSP|Game Boy Advance|Analogue Pocket|ESP32-C3|Raspberry Pi Pico|Flipper Zero|TI-89|NumWorks|Stream Deck|Cloud Phone|Pebble Time 2|M5Stack PaperS3|iPhone|Android|Android Automotive|Wear OS"
                  r"|Apple Watch|Apple Vision Pro|Meta Ray-Ban Display|Even Realities G2|Steam Deck|macroquad|Python|ESP32|Pebble)(?:\*\*|</b>)?")


class Piece:
    """A piece to translate: `text` is its words as the translator sees them, `links` the addresses its numbers stand
    for, and `html` whether it's written in HTML's tags rather than Markdown's."""

    def __init__(self, kind, text, links=(), html=False):
        self.kind, self.text, self.links, self.html = kind, text, list(links), html


def simplify(kind, raw, html, english=None):
    """The piece whose source is `raw`. `english` is the piece it translates, whose numbers its links take."""
    links = list(english.links) if english else []

    def number(link):
        if link not in links:
            links.append(link)
        return links.index(link) + 1

    text = re.sub(r"[ \t\n]+", " ", raw).strip(" ")
    if html:
        text = re.sub(r'<a href="([^"]*)"><code>([^<]*)</code></a>', lambda m: "{%d}" % number((m[1], m[2])), text)
        text = re.sub(r'<a href="([^"]*)">(▶ [^<]*)</a>', lambda m: "{%d}" % number((m[1], LIVE)), text)
        text = re.sub(r'<a href="([^"]*)">(.*?)</a>', lambda m: f"[{m[2]}]({number((m[1], None))})", text)
        text = re.sub(r"</?code>", "`", re.sub(r"</?b>", "**", text))
    else:
        text = re.sub(r"\]\(([^)\s]+)\)", lambda m: f"]({number((m[1], None))})", text)
    return Piece(kind, text, links, html)


def restore(piece, text, live):
    """The source of `piece` with the words `text`."""
    if piece.html:
        text = re.sub(r"`([^`]*)`", r"<code>\1</code>", text)
        text = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", text)
        text = re.sub(r"\[([^\]]*)\]\((\d+)\)", lambda m: f'<a href="{piece.links[int(m[2]) - 1][0]}">{m[1]}</a>', text)

        def whole(m):
            link, words = piece.links[int(m[1]) - 1]
            words = f"▶ {live}" if words == LIVE else f"<code>{words}</code>"
            return f'<a href="{link}">{words}</a>'
        return re.sub(r"\{(\d+)\}", whole, text)
    return re.sub(r"\]\((\d+)\)", lambda m: f"]({piece.links[int(m[1]) - 1][0]})", text)


def cut(text):
    """`text`, a README, as a list of strings to copy and pieces to translate."""
    parts, copied = [], []

    def copy(s):
        # A picture's description is a piece of its own, inside what's copied.
        for i, s in enumerate(re.split(r'(?<=\balt=")([^"]+)(?=")', s)):
            if i % 2:
                flush()
                parts.append(Piece("alt", s))
            elif s:
                copied.append(s)

    def flush():
        if copied:
            parts.append("".join(copied))
            copied.clear()

    def piece(kind, raw, html):
        # What's around the words and isn't one is copied.
        raw_words = LEAD.sub("", raw, count=1)
        lead = raw[:len(raw) - len(raw_words)]
        words = TAIL.sub("", raw_words, count=1)
        copy(lead)
        if WORD.search(words) and not SAME.fullmatch(words):
            flush()
            parts.append(simplify(kind, words, html))
        else:
            copy(words)
        copy(raw_words[len(words):])

    def block(lines):
        first = lines[0]
        if first.startswith("#"):
            marks, words = first.split(" ", 1)
            copy(marks + " ")
            piece("heading", words, False)
            copy("\n")
        elif first.startswith("|"):
            for line in lines:
                cells = line.strip().strip("|").split("|")
                copy("|")
                for cell in cells:
                    if re.fullmatch(r"\s*(:?-+:?|<a\b.*</a>)?\s*", cell):
                        copy(cell)
                    else:
                        copy(" ")
                        piece("cell", cell.strip(), False)
                        copy(" ")
                    copy("|")
                copy("\n")
        elif first.startswith("- "):
            items = []
            for line in lines:
                if line.startswith("- "):
                    items.append([line[2:]])
                else:
                    items[-1].append(line)
            for item in items:
                copy("- ")
                piece("item", " ".join(item), False)
                copy("\n")
        elif first.startswith("<"):
            for line in lines:
                piece("words", line, True)
                copy("\n")
        else:
            piece("paragraph", " ".join(lines), False)
            copy("\n")

    lines, fenced = [], False
    for line in text.split("\n"):
        if line.startswith("```"):
            if lines:
                block(lines)
                lines = []
            fenced = not fenced
            copy(line + "\n")
        elif fenced:
            copy(line + "\n")
        elif line.strip():
            lines.append(line)
        else:
            if lines:
                block(lines)
                lines = []
            copy("\n")
    flush()
    if isinstance(parts[-1], str):
        parts[-1] = parts[-1].rstrip("\n") + "\n"
    return parts


def english(text):
    return cut(NAMES.sub("", text))


def anchor(heading):
    """The name GitHub gives a heading, for a link to it."""
    return re.sub(r"[^\w\- ]", "", re.sub(r"\]\(\d+\)", "", heading).lower()).replace(" ", "-")


RELATIVE = re.compile(r'(\]\(|\b(?:src|href|srcset)=")(?![a-z][a-z0-9+.-]*:|#|/)', re.I)


def names(at, here):
    """The list of languages, for README.md or a page: `at` is where the pages are from there, `here` the page's own."""
    links = [("en", "English", README if at else "../../" + README)]
    links += [(code, name, f"{at}README.{code}.md") for code, (name, _, _) in LANGUAGES.items()]
    links = [f"<b>{name}</b>" if code == here else f'<a href="{link}">{name}</a>' for code, name, link in links]
    return "<!-- languages -->\n<p align=\"center\">\n  " + " ·\n  ".join(links) + "\n</p>\n<!-- /languages -->\n\n"


def starts_from_the_left(text):
    """Whether the first letter of `text` is one that reads from the left."""
    return next((d == "L" for d in map(unicodedata.bidirectional, text) if d in ("L", "R", "AL")), False)


def page(code, parts, words, blob, date):
    """The page in the language `code`: README.md's `parts` with the translations in `words`, by their English."""
    out, live, before = [], LANGUAGES[code][1], ""
    for part in parts:
        if isinstance(part, str):
            before = part
            out.append(part)
            continue
        text = restore(part, words.get(part.text, part.text), live)
        if code in RIGHT_TO_LEFT and part.kind in ("heading", "paragraph", "item") and starts_from_the_left(text):
            # GitHub lines a paragraph or a list up by its first letter, so one that starts with "Ruin" would go left.
            text = RLM + text
        if part.kind == "heading":
            # A heading's own name changes with its words, so it gets the English one too, which links use.
            marks = re.search(r"#+ $", before)[0]
            out[-1] = out[-1][:-len(marks)] + f'<a id="{anchor(part.text)}"></a>\n\n' + marks
        out.append(text)
    text = "".join(out)
    if code in RIGHT_TO_LEFT:
        # Code reads from the left, or `ui!` would show as `!ui`.
        text = re.sub(r"^```\w.*?^```$|`[^`\n]+`|<code>[^<]*</code>",
                      lambda m: f'<div dir="ltr">\n\n{m[0]}\n\n</div>' if m[0].startswith("```") else f"{LTR}{m[0]}</span>",
                      text, flags=re.M | re.S)
        text = f'<div dir="rtl">\n\n{text.rstrip()}\n\n</div>\n'
    text = RELATIVE.sub(lambda m: m[1] + "../../", text)
    text = re.sub(re.escape(FILM) + r'(?=[")])', f"{FILM}#lang={code}", text)
    note = LANGUAGES[code][2].format(date=date, readme="../../" + README, issues=ISSUES)
    return (f"<!-- From README.md {blob}, {date}. Correct the words here freely; scripts/readme_languages.py keeps them "
            f"when README.md changes. -->\n\n{names('', code)}> {note}\n\n{text}")


def translations(text, old):
    """What the page `text` translates each piece of `old`, the README.md it was made from, to."""
    text = NAMES.sub("", text.split("\n", 2)[2])
    text = OWN.sub("", re.sub(LTR + "(.*?)</span>", r"\1", re.sub(r"\A> .*\n\n", "", text)))
    text = re.sub(r'(\]\(|\b(?:src|href|srcset)=")\.\./\.\./', r"\1", text)
    text = re.sub(re.escape(FILM) + r"#lang=[\w-]+", FILM, text)
    before = [p for p in english(old) if isinstance(p, Piece)]
    after = [p for p in cut(text) if isinstance(p, Piece)]
    for a, b in zip(before, after):
        if a.kind != b.kind:
            sys.exit(f"The page no longer follows the README it was made from, at {b.text[:80]!r} for {a.text[:80]!r}")
    if len(before) != len(after):
        sys.exit(f"The page has {len(after)} pieces, and the README it was made from has {len(before)}")
    words = {}
    for a, b in zip(before, after):
        raw = restore(b, b.text, "live")
        b = simplify(b.kind, raw, b.html, a)
        # A description left in English isn't a translation, but a name that stays the same is one.
        if a.kind != "alt" or a.text != b.text:
            words[a.text] = b.text.removeprefix(RLM)
    return words


def wrong(piece, text):
    """What's wrong with `text` as a translation of `piece`, if anything."""
    def marks(s):
        return sorted(re.findall(r"\]\(\d+\)|\{\d+\}", s)), sorted(re.findall(r"`[^`]*`", s))
    (links, code), (its_links, its_code) = marks(piece.text), marks(text)
    if links != its_links:
        return f"its links are {its_links}, not {links}"
    if code != its_code:
        return f"its code is {its_code}, not {code}"
    if piece.text.count("**") != text.count("**"):
        return "its bold words don't match"
    if piece.kind == "alt" and '"' in text:
        return 'a description can\'t have a "'
    if "\n" in text:
        return "it has a line break"


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def write(path, text):
    os.makedirs(os.path.dirname(os.path.join(ROOT, path)), exist_ok=True)
    with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def known(code):
    """What the page in the language `code` has translated already."""
    path = f"{FOLDER}/README.{code}.md"
    if not os.path.exists(os.path.join(ROOT, path)):
        return {}
    text = read(path)
    made = FROM.match(text)
    if not made:
        sys.exit(f"{path} doesn't start with the README.md it was made from")
    try:
        old = git("cat-file", "blob", made[1])
    except subprocess.CalledProcessError:
        sys.exit(f"{path} was made from a README.md that isn't in this clone: fetch main's whole history")
    return translations(text, old)


def missing(parts, words, alt=True):
    """The pieces of `parts` that `words` has no translation of, each once, with its number. The pictures' descriptions
    are numbered after everything else."""
    seen, out = {}, []
    for part in sorted((p for p in parts if isinstance(p, Piece)), key=lambda p: p.kind == "alt"):
        if part.text not in seen:
            seen[part.text] = len(seen) + 1
            if part.text not in words and (alt or part.kind != "alt"):
                out.append((seen[part.text], part))
    return out


def update(code, parts, date):
    """Writes the page again when only what's copied has changed, such as code or an address. Says what was done, or
    which pieces are to be translated first; None when the page is up to date."""
    words = known(code)
    left = missing(parts, words, alt=False)
    if left:
        return "to translate: " + ", ".join(f"@{number}" for number, _ in left)
    path = f"{FOLDER}/README.{code}.md"
    had = read(path)
    # With the old README's hash and date, so that these alone don't count as a change.
    if page(code, parts, words, *FROM.match(had).groups()) == had:
        return None
    write(path, page(code, parts, words, git("hash-object", "-w", README).strip(), date))
    return "written again, with nothing to translate"


def fill(code, answers, parts, date):
    words = known(code)
    by_number = dict(missing(parts, {}))
    new = {number for number, _ in missing(parts, words)}
    for number, text in re.findall(r"^@(\d+)\n(.*?)(?=^@\d+$|\Z)", answers + "\n", re.M | re.S):
        piece, text = by_number.get(int(number)), text.strip()
        if not piece:
            sys.exit(f"README.md has no piece {number}")
        if int(number) not in new:
            sys.exit(f"Piece {number} is translated already, and its English hasn't changed: correct it in the page itself")
        fault = wrong(piece, text)
        if fault:
            sys.exit(f"Piece {number}: {fault}\n  {piece.text}\n  {text}")
        words[piece.text] = text
    left = missing(parts, words, alt=False)
    if left:
        sys.exit("Still to translate: " + ", ".join(f"@{number}" for number, _ in left))
    blob = git("hash-object", "-w", README).strip()
    write(f"{FOLDER}/README.{code}.md", page(code, parts, words, blob, date))


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("what", nargs="?", choices=["status", "update", "todo", "fill", "links"], default="status")
    ap.add_argument("language", nargs="?", choices=list(LANGUAGES))
    ap.add_argument("answers", nargs="?", help="the file with the translated pieces")
    ap.add_argument("--alt", action="store_true", help="the pictures' descriptions too")
    ap.add_argument("--date", help="the day to put on the page, instead of today")
    args = ap.parse_args()
    text = read(README)
    if args.what == "links":
        # After the paragraph of links at the top, the first that has no badges.
        text = NAMES.sub("", text)
        at = text.index("</p>\n\n", text.index("</h3>")) + len("</p>\n\n")
        write(README, text[:at] + names(FOLDER + "/", "en") + text[at:])
        return
    parts = english(text)
    if args.what == "status":
        for code in LANGUAGES:
            words = known(code)
            left = missing(parts, words)
            pictures = sum(p.kind == "alt" for _, p in left)
            print(f"{code}: " + (f"{len(left) - pictures} pieces and {pictures} descriptions to translate"
                                 if words else "not started"))
        return
    if args.date is None:
        args.date = datetime.date.today().isoformat()
    if args.what == "update":
        done = {code: update(code, parts, args.date) for code in LANGUAGES}
        for code, what in done.items():
            if what:
                print(f"{code}: {what}")
        if not any(done.values()):
            print("Nothing changed: every page is up to date")
        return
    if not args.language:
        ap.error("which language?")
    if args.what == "todo":
        for number, piece in missing(parts, known(args.language), args.alt):
            print(f"@{number}\n{piece.text}")
    else:
        with open(args.answers, encoding="utf-8") as f:
            fill(args.language, f.read(), parts, args.date)


if __name__ == "__main__":
    main()
