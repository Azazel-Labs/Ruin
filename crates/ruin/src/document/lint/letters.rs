//! The letters of a game's translations that no font has, found before a player sees an empty box.

use std::collections::HashSet;

use super::super::*;

impl Document {
    /// A warning, `no-glyph`, when `text`, the translation file called `file`, has letters that no font here has: not one the
    /// page or the app loaded, the built-in one, or an installed one where those are used
    /// ([`Document::set_system_fonts`]). It's at the first of them, and counts them.
    ///
    /// Of a gettext file (`.po`), only what's translated counts. Of every other, such as JSON, Fluent or a table of comma-separated values, each
    /// letter in it does, also one written as `\u4e2d`.
    ///
    /// ```
    /// # use ruin::Document;
    /// let mut doc = Document::from_html("menu.html", "<p>Play</p>");
    /// assert!(doc.letter_lints("fr.json", r#"{ "play": "Démarrer" }"#).is_empty());
    /// let found = doc.letter_lints("ja.json", r#"{ "play": "はじめる" }"#);
    /// assert!(found[0].message.contains("4 letters"));
    /// ```
    pub fn letter_lints(&mut self, file: &str, text: &str) -> Vec<Diagnostic> {
        let ext = Path::new(file).extension().unwrap_or_default();
        let said = match ext.eq_ignore_ascii_case("po") {
            true => po_words(text),
            false => vec![(0, text)],
        };
        // Each letter once, with where it's first.
        let mut seen = HashSet::new();
        let mut letters: Vec<(char, Span)> = Vec::new();
        for (from, words) in said {
            for (c, at, len) in unescaped(words) {
                if !c.is_ascii() && seen.insert(c) {
                    letters.push((c, Span::new(from + at, from + at + len)));
                }
            }
        }
        let lacks = self.engine.lacks(&letters.iter().map(|l| l.0).collect::<String>());
        let Some(first) = lacks.first() else { return Vec::new() };
        let span = letters.iter().find(|l| l.0 == *first).map_or(Span::new(0, 0), |l| l.1);
        let shown: String = lacks.iter().take(8).collect();
        let message = match lacks.len() {
            1 => format!("no font here has `{shown}`, so it's drawn as an empty box"),
            n if n <= 8 => {
                format!("no font here has {n} letters of this translation, `{shown}`: they're drawn as empty boxes")
            }
            n => {
                format!("no font here has {n} letters of this translation, `{shown}...`: they're drawn as empty boxes")
            }
        };
        let source = self.sources.add(file, text);
        let help = "name a font that has them in the page's `font-family`, and load it with `@font-face`";
        vec![Diagnostic::warning("no-glyph", source, span, message).with_help(help)]
    }
}

/// The characters of `text`, each with where it is and its length there, with `\u4e2d` read as the character it stands for.
fn unescaped(text: &str) -> impl Iterator<Item = (char, usize, usize)> {
    let unit = |at: usize| {
        let hex = text.get(at..at + 6)?.strip_prefix("\\u")?;
        u16::from_str_radix(hex, 16).ok()
    };
    let mut at = 0;
    std::iter::from_fn(move || {
        let c = text[at..].chars().next()?;
        let (c, len) = match unit(at) {
            // One past the first 65,536 is written as two.
            Some(high @ 0xd800..0xdc00) => match char::decode_utf16([high, unit(at + 6).unwrap_or(0)]).next() {
                Some(Ok(both)) => (both, 12),
                _ => (' ', 6),
            },
            Some(one) => (char::from_u32(one.into()).unwrap_or(' '), 6),
            // The one after a backslash isn't the start of another: `\\u4e2d` is those very letters.
            None if text[at..].starts_with("\\\\") => (c, 2),
            None => (c, c.len_utf8()),
        };
        at += len;
        Some((c, at - len, len))
    })
}

/// What a gettext file's translator wrote, with where: no comment, none of the game's own words, and not the header, which has
/// the translator's name.
fn po_words(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let (mut at, mut said, mut header) = (0, false, false);
    for line in text.split_inclusive('\n') {
        let words = line.trim_start();
        if let Some(id) = words.strip_prefix("msgid ") {
            (said, header) = (false, id.trim() == r#""""#);
        } else if words.starts_with("msgstr") {
            said = true;
        } else if words.starts_with('"') {
            // More of the line before: of a long `msgid`, which starts with an empty one.
            header &= said;
        } else {
            said = false;
        }
        if said && !header {
            out.push((at, line));
        }
        at += line.len();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(file: &str, text: &str) -> Option<(String, String)> {
        let mut doc = Document::from_html("t.html", "<p>x</p>");
        let mut found = doc.letter_lints(file, text);
        assert!(found.len() <= 1);
        let d = found.pop()?;
        assert_eq!(d.code, "no-glyph");
        assert!(doc.render_diagnostics(std::slice::from_ref(&d)).contains(file));
        Some((text[d.span.start as usize..d.span.end as usize].to_owned(), d.message))
    }

    #[test]
    fn letters_no_font_has_are_counted_and_the_first_is_shown() {
        assert_eq!(told("fr.json", r#"{"quit": "Quitter à l’écran d’accueil…"}"#), None);
        let (first, said) = told("ja.json", r#"{"quit": "Ø 終了終"}"#).unwrap();
        assert_eq!(first, "終");
        assert_eq!(
            said,
            "no font here has 2 letters of this translation, `終了`: they're drawn as empty boxes"
        );
        let (_, said) = told("ja.ftl", "quit = ゲームを終了してもよろしいですか").unwrap();
        assert!(
            said.contains("15 letters") && said.contains("`ゲームを終了して...`"),
            "{said}"
        );
    }

    #[test]
    fn escaped_letters_are_letters() {
        let (first, said) = told("ja.json", r#"{"quit": "\u7d42"}"#).unwrap();
        assert_eq!((first.as_str(), said.contains("`終`")), (r"\u7d42", true), "{said}");
        // One of two units, and a backslash that is itself.
        let (first, said) = told("zh.json", r#"{"a": "\ud842\udfb7"}"#).unwrap();
        assert_eq!((first.len(), said.contains('\u{20bb7}')), (12, true), "{said}");
        for fine in [
            r#"{"a": "\\u7d42"}"#,
            r#"{"a": "\ud842"}"#,
            r#"{"a": "\u"}"#,
            r#"{"a": "\u7dé"}"#,
        ] {
            assert_eq!(told("a.json", fine), None, "{fine}");
        }
    }

    #[test]
    fn only_what_a_gettext_file_translates_counts() {
        let po = |last: &str| {
            format!(
                "# 翻訳者\nmsgid \"\"\nmsgstr \"\"\n\"Last-Translator: 山田\\n\"\n\n#: 頁.html\nmsgctxt \"鍵\"\nmsgid \"\"\n\"語\"\n\
                 msgstr \"\"\n\"{last}\"\n\n#~ msgid \"古\"\n#~ msgstr \"古\"\n"
            )
        };
        assert_eq!(told("ja.po", &po("Fin")), None);
        assert_eq!(told("ja.PO", &po("終")).unwrap().0, "終");
        assert_eq!(told("ja.po", "msgid \"a\"\nmsgstr[0] \"終\"").unwrap().0, "終");
    }
}
