//! What an app knows, written in Markdown: as elements of the editor's own, so that a page's styles for its own headings and
//! lists aren't for these.

use pulldown_cmark::{Alignment, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// More than this would take long to lay out, and nobody reads it in a small box.
const MOST: usize = 100_000;

/// What an app's Markdown is as a page's own markup. `colored` says which pieces some code has in a language, and the classes of
/// each. HTML in it is left out, as in VS Code, and a picture is its description: nothing is loaded from elsewhere.
pub(super) fn markup(text: &str, colored: impl Fn(&str, &str) -> Vec<(String, String)>) -> String {
    let text = match text.char_indices().nth(MOST) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    };
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut writer = Writer {
        out: "<ruin-code-md>".to_owned(),
        code: None,
        links: Vec::new(),
        columns: Vec::new(),
        column: 0,
        heads: false,
    };
    for event in Parser::new_ext(&text, options) {
        writer.write(event, &colored);
    }
    writer.out += "</ruin-code-md>";
    writer.out
}

struct Writer {
    out: String,
    /// The language and the text of the code that's being read.
    code: Option<(String, String)>,
    /// For each link that's open, whether it goes anywhere.
    links: Vec<bool>,
    columns: Vec<Alignment>,
    column: usize,
    /// It's in the first row of a table.
    heads: bool,
}

impl Writer {
    fn write(&mut self, event: Event<'_>, colored: &impl Fn(&str, &str) -> Vec<(String, String)>) {
        match event {
            Event::Text(text) => match &mut self.code {
                Some((_, code)) => *code += &text,
                None => escape(&mut self.out, &text),
            },
            Event::Code(text) => {
                self.out += "<ruin-code-md-code>";
                escape(&mut self.out, &text);
                self.out += "</ruin-code-md-code>";
            }
            Event::SoftBreak => self.out.push('\n'),
            Event::HardBreak => self.out += "<br>",
            Event::Rule => self.out += r#"<ruin-code-md-rule role="separator"></ruin-code-md-rule>"#,
            Event::TaskListMarker(done) => self.out += if done { "☑ " } else { "☐ " },
            Event::Start(Tag::CodeBlock(kind)) => self.code = Some((language(&kind), String::new())),
            Event::End(TagEnd::CodeBlock) => {
                let Some((language, code)) = self.code.take() else {
                    return;
                };
                self.out += "<ruin-code-md-block>";
                pieces(&mut self.out, &colored(code.trim_end(), &language));
                self.out += "</ruin-code-md-block>";
            }
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            // Math and footnotes aren't asked for, and VS Code leaves HTML out.
            Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::FootnoteReference(_)
            | Event::Html(_)
            | Event::InlineHtml(_) => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph => self.out += "<ruin-code-md-p>",
            Tag::Heading { level, .. } => {
                let level = level as usize;
                self.out += &format!(r#"<ruin-code-md-h class="h{level}" role="heading" aria-level="{level}">"#);
            }
            Tag::BlockQuote(_) => self.out += r#"<ruin-code-md-quote role="blockquote">"#,
            Tag::List(None) => self.out += r#"<ruin-code-md-list role="list">"#,
            // Counting starts with the one after.
            Tag::List(Some(first)) => {
                let before = i64::try_from(first).unwrap_or_default() - 1;
                self.out += &format!(
                    r#"<ruin-code-md-list class="numbers" role="list" style="counter-reset: list-item {before}">"#
                );
            }
            Tag::Item => self.out += r#"<ruin-code-md-item role="listitem">"#,
            Tag::Table(columns) => {
                self.columns = columns;
                self.out += r#"<ruin-code-md-table role="table">"#;
            }
            Tag::TableHead | Tag::TableRow => {
                self.heads = matches!(tag, Tag::TableHead);
                self.column = 0;
                self.out += r#"<ruin-code-md-row role="row">"#;
            }
            Tag::TableCell => {
                let side = match self.columns.get(self.column) {
                    Some(Alignment::Center) => " center",
                    Some(Alignment::Right) => " right",
                    _ => "",
                };
                let (class, role) = if self.heads {
                    ("head", "columnheader")
                } else {
                    ("", "cell")
                };
                self.column += 1;
                self.out += &format!(r#"<ruin-code-md-cell class="{class}{side}" role="{role}">"#);
            }
            Tag::Emphasis => self.out += "<ruin-code-md-em>",
            Tag::Strong => self.out += "<ruin-code-md-strong>",
            Tag::Strikethrough => self.out += "<ruin-code-md-gone>",
            Tag::Link { dest_url, .. } => {
                let goes = may_go_to(&dest_url);
                self.links.push(goes);
                if goes {
                    self.out += "<a class=\"ruin-code-md-link\" href=\"";
                    escape(&mut self.out, &dest_url);
                    self.out += "\">";
                }
            }
            // What's in it is its description.
            Tag::Image { .. } => {}
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        self.out += match tag {
            TagEnd::Paragraph => "</ruin-code-md-p>",
            TagEnd::Heading(_) => "</ruin-code-md-h>",
            TagEnd::BlockQuote(_) => "</ruin-code-md-quote>",
            TagEnd::List(_) => "</ruin-code-md-list>",
            TagEnd::Item => "</ruin-code-md-item>",
            TagEnd::Table => "</ruin-code-md-table>",
            TagEnd::TableHead | TagEnd::TableRow => "</ruin-code-md-row>",
            TagEnd::TableCell => "</ruin-code-md-cell>",
            TagEnd::Emphasis => "</ruin-code-md-em>",
            TagEnd::Strong => "</ruin-code-md-strong>",
            TagEnd::Strikethrough => "</ruin-code-md-gone>",
            TagEnd::Link if self.links.pop() == Some(true) => "</a>",
            _ => "",
        };
    }
}

/// Text that came from a language server can't run anything by being clicked.
fn may_go_to(address: &str) -> bool {
    let scheme = address
        .split(':')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    !address.is_empty() && !matches!(&*scheme, "javascript" | "data" | "command" | "vbscript")
}

/// The language of some code, which is what comes first after the three backticks: `rust,ignore` is Rust.
fn language(kind: &CodeBlockKind<'_>) -> String {
    match kind {
        CodeBlockKind::Fenced(info) => info
            .split([',', ' ', '{', ':', '?'])
            .next()
            .unwrap_or_default()
            .to_owned(),
        CodeBlockKind::Indented => String::new(),
    }
}

/// Writes code whose pieces have these classes.
pub(super) fn pieces(out: &mut String, all: &[(String, String)]) {
    for (text, class) in all {
        *out += "<ruin-code-piece class=\"";
        escape(out, class);
        *out += "\">";
        escape(out, text);
        *out += "</ruin-code-piece>";
    }
}

fn escape(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => *out += "&amp;",
            '<' => *out += "&lt;",
            '>' => *out += "&gt;",
            '"' => *out += "&quot;",
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> String {
        let out = markup(text, |code, language| vec![(code.to_owned(), language.to_owned())]);
        out.replace("ruin-code-md-", "").replace("ruin-code-md", "md")
    }

    #[test]
    fn markdown_is_elements_of_the_editors_own() {
        for (text, expected) in [
            (
                "a *b* **c** ~~d~~\ne",
                "<p>a <em>b</em> <strong>c</strong> <gone>d</gone>\ne</p>",
            ),
            (
                "# A `b<c>`",
                r#"<h class="h1" role="heading" aria-level="1">A <code>b&lt;c&gt;</code></h>"#,
            ),
            (
                "```rust,ignore\nlet a = \"<b>\";\n```",
                r#"<block><ruin-code-piece class="rust">let a = &quot;&lt;b&gt;&quot;;</ruin-code-piece></block>"#,
            ),
            (
                "3. a\n4. b",
                r#"<list class="numbers" role="list" style="counter-reset: list-item 2"><item role="listitem">a</item><item role="listitem">b</item></list>"#,
            ),
            (
                "- [x] a",
                r#"<list role="list"><item role="listitem">☑ a</item></list>"#,
            ),
            (
                "|a|b|\n|-|-:|\n|c|d|",
                r#"<table role="table"><row role="row"><cell class="head" role="columnheader">a</cell><cell class="head right" role="columnheader">b</cell></row><row role="row"><cell class="" role="cell">c</cell><cell class=" right" role="cell">d</cell></row></table>"#,
            ),
            (
                "> a\n\n---",
                r#"<quote role="blockquote"><p>a</p></quote><rule role="separator"></rule>"#,
            ),
        ] {
            assert_eq!(plain(text), format!("<md>{expected}</md>"), "{text:?}");
        }
    }

    #[test]
    fn what_it_has_from_elsewhere_does_nothing() {
        for (text, expected) in [
            (
                r#"[a](https://b.c/?d="e"&f)"#,
                r#"<p><a class="link" href="https://b.c/?d=&quot;e&quot;&amp;f">a</a></p>"#,
            ),
            ("[a](javascript:b) [c](Command:d) [e]()", "<p>a c e</p>"),
            ("![a *b*](https://c.d/e.png)", "<p>a <em>b</em></p>"),
            ("a <img src=b onerror=c> <b>d</b>", "<p>a  d</p>"),
            ("<script>a</script>\n\nb", "<p>b</p>"),
            (r#"a & "b" \<c>"#, "<p>a &amp; &quot;b&quot; &lt;c&gt;</p>"),
        ] {
            assert_eq!(plain(text), format!("<md>{expected}</md>"), "{text:?}");
        }
        assert!(plain(&"a".repeat(MOST + 10)).ends_with("a…</p></md>"));
    }
}
